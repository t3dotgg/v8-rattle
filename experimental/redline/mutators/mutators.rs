// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/mutators/mutators.cc

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::base::log::{redline_error, string_printf};
use crate::experimental::redline::copies::lib::memory::{
    make_unique_call_mutator, make_unique_combine_mutator, make_unique_duplicate_mutator, make_unique_explore_mutator,
    make_unique_expression_mutator, make_unique_input_mutator, make_unique_operation_mutator,
    make_unique_probing_mutator, make_unique_remove_mutator, make_unique_reorder_mutator, make_unique_splice_mutator,
    make_unique_with_2_args_0, make_unique_with_2_args_bool, make_unique_with_2_args_string, make_unique_wrap_mutator,
};
use crate::experimental::redline::core_::{ast_builder, program};
use crate::experimental::redline::core_::adaptive_selector::{ADAPTIVE_SELECTOR_NAME, AdaptiveSelector};
use crate::experimental::redline::core_::ast_builder::{
    anchor, array, arrow, arrow_expr, await_, binary, block, bool_, call, call_method, class_method_expression, cond,
    counted_loop, expr_stmt, for_of, function, id, if_, labeled, let_, logical, make, method, num, object, prop,
    return_, seq, spread, str_, try_, unary,
};
use crate::experimental::redline::core_::builder::{
    Builder, BuilderContext, BuilderSlot, ExpressionRole, JsType, MemberSlot, Variable, js_type,
};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::Environment;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::core_::selection::{
    NO_CHOICE, SelectorRegistry, SelectorRegistryEntry, read_weight_overrides,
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
use crate::experimental::redline::fast::printer::{PrintOptions, print_with_spans};
use crate::experimental::redline::fast::scope::{Binding, rename_binding};
use crate::experimental::redline::fast::tree::Tree;
use crate::experimental::redline::generators::codegen::{CodeGen, is_identifier_name};
use crate::experimental::redline::generators::generator::{GenContext, Generator, GeneratorSet};
use crate::experimental::redline::generators::generators::{FnGenerator, note_generator_used};
use crate::experimental::redline::generators::values_generators::cannot_throw_value_generators;
use crate::experimental::redline::mutators::explore::ExploreProbe;
use crate::experimental::redline::mutators::mutator::{MutationContext, Mutator, MutatorSet};
use crate::lib::algorithm::{find_ptr_wrap_iter, find_wrap_iter};
use crate::lib::functional::function_2;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::math::{abs_f64, isinf_f64};
use crate::lib::memory::{
    ProgramPtr, UniquePtrMutatorSelector, allocator, default_delete, eq_value_ptrrtcvoid, make_unique,
    make_unique_with_args_i8, make_unique_with_args_string_pair, unique_ptr,
};
use crate::lib::string::{
    BasicStringShortI8, CharTraitsI8, add, add_str, add_str_copy, add_string, add_string_copy, add_string_string,
    add_string_string_copy, eq_str, string,
};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::swap_mut;
use crate::lib::vector::{VectorStringPairF64, vector};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapNode, FlatHashMapPolicy};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetBinding, FlatHashSetNode, FlatHashSetPolicy, FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{
    HashEqEq, HashEqHash, StringEq, StringHash,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorNode, ne_2, raw_hash_set_2, raw_hash_set_const_iterator,
};
use crate::third_party::libc__::src::src::string::to_string_usize;
use rt::{Place as _, Ptr, Text as _};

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
            declared_labels: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            needs_function: other.needs_function,
            needs_async: other.needs_async,
            needs_generator: other.needs_generator,
            needs_break: other.needs_break,
            needs_continue: other.needs_continue,
            needs_sloppy: other.needs_sloppy,
            needs_arguments: other.needs_arguments,
            needs_super: other.needs_super,
            needs_new_target: other.needs_new_target,
            has_external_label: other.has_external_label,
            has_lexical_declaration: other.has_lexical_declaration,
            declared_labels: vector::new_copy(other.declared_labels.p()),
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().needs_function = other.needs_function;
        self.m().needs_async = other.needs_async;
        self.m().needs_generator = other.needs_generator;
        self.m().needs_break = other.needs_break;
        self.m().needs_continue = other.needs_continue;
        self.m().needs_sloppy = other.needs_sloppy;
        self.m().needs_arguments = other.needs_arguments;
        self.m().needs_super = other.needs_super;
        self.m().needs_new_target = other.needs_new_target;
        self.m().has_external_label = other.has_external_label;
        self.m().has_lexical_declaration = other.has_lexical_declaration;
        self.declared_labels.assign_move(other.declared_labels.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.declared_labels.destroy(); }
}

impl rt::Destroy for Requirements {
    #[inline(always)]
    unsafe fn destroy(this: *mut Requirements) { Requirements::destroy(&*this) }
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
    pub unsafe fn new() -> Self { Self { req: Requirements::new(), labels: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.labels.destroy();
        self.req.destroy();
    }

    #[inline]
    pub unsafe fn analyze(&self, ret: Ptr<Requirements>, root: Ptr<Node>) {
        self.req.assign_move(Ptr::to(&mut rt::scoped(Requirements::new()).0));
        if root.is::<{ VariableDeclaration::KIND as u8 }>() {
            let k = (*root).cast_mut::<VariableDeclaration>().declaration_kind;
            self.m().req.has_lexical_declaration = !matches!(k, VariableKind::Var);
        } else if root.is::<{ ClassDeclaration::KIND as u8 }>() {
            self.m().req.has_lexical_declaration = true;
        }
        self.visit(root, 0, 0, 0, 0);
        *ret.m() = Requirements::new_copy(self.req.p());
    }

    #[inline]
    pub unsafe fn visit(&self, node: Ptr<Node>, fn_depth: i32, this_fn_depth: i32, loop_depth: i32, switch_depth: i32) {
        if node.is_null() {
            return;
        }
        match node.kind {
            NodeKind::ReturnStatement => {
                if fn_depth == 0 {
                    self.m().req.needs_function = true;
                }
            }
            NodeKind::AwaitExpression => {
                if fn_depth == 0 {
                    self.m().req.needs_async = true;
                }
            }
            NodeKind::YieldExpression => {
                if fn_depth == 0 {
                    self.m().req.needs_generator = true;
                }
            }
            NodeKind::ForOfStatement => {
                if (*node).cast_mut::<ForOfStatement>().is_await && fn_depth == 0 {
                    self.m().req.needs_async = true;
                }
            }
            NodeKind::BreakStatement => {
                let label = (*node).cast_mut::<BreakStatement>().label;
                if !label.is_null() {
                    if !self.has_label(label.name) {
                        self.m().req.has_external_label = true;
                    }
                } else if loop_depth == 0 && switch_depth == 0 {
                    self.m().req.needs_break = true;
                }
                return;
            }
            NodeKind::ContinueStatement => {
                let label = (*node).cast_mut::<ContinueStatement>().label;
                if !label.is_null() {
                    if !self.has_label(label.name) {
                        self.m().req.has_external_label = true;
                    }
                } else if loop_depth == 0 {
                    self.m().req.needs_continue = true;
                }
                return;
            }
            NodeKind::WithStatement => {
                self.m().req.needs_sloppy = true;
            }
            NodeKind::UnaryExpression => {
                let u = (*node).cast_mut::<UnaryExpression>();
                if matches!(u.op, UnaryOp::Delete) && u.argument.is::<{ Identifier::KIND as u8 }>() {
                    self.m().req.needs_sloppy = true;
                }
            }
            NodeKind::NumericLiteral => {
                if is_legacy_octal((*node).cast_mut::<NumericLiteral>().raw) {
                    self.m().req.needs_sloppy = true;
                }
                return;
            }
            NodeKind::Identifier => {
                if eq((*node).cast_mut::<Identifier>().name, string_view::of(c"arguments")) && this_fn_depth == 0 {
                    self.m().req.needs_arguments = true;
                }
                return;
            }
            NodeKind::Super => {
                if this_fn_depth == 0 {
                    self.m().req.needs_super = true;
                }
                return;
            }
            NodeKind::MetaProperty => {
                if matches!((*node).cast_mut::<MetaProperty>().meta_kind, MetaPropertyKind::NewTarget)
                    && this_fn_depth == 0
                {
                    self.m().req.needs_new_target = true;
                }
                return;
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data_mut(node);
                let next_this = this_fn_depth.wrapping_add(if fn_.is_arrow { 0 } else { 1 });
                rt::scoped!(vector<string_view, allocator<string_view>>, saved = vector::new_move(self.labels.p()));
                self.labels.clear();
                for_each_child(node, move |child: Ptr<Node>| {
                    self.visit(child, fn_depth.wrapping_add(1), next_this, 0, 0);
                });
                self.labels.assign_move(saved.p());
                return;
            }
            NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                rt::scoped!(vector<string_view, allocator<string_view>>, saved = vector::new_move(self.labels.p()));
                self.labels.clear();
                for_each_child(node, move |child: Ptr<Node>| {
                    self.visit(child, fn_depth.wrapping_add(1), this_fn_depth.wrapping_add(1), 0, 0);
                });
                self.labels.assign_move(saved.p());
                return;
            }
            NodeKind::LabeledStatement => {
                let l = (*node).cast_mut::<LabeledStatement>();
                if fn_depth == 0 {
                    self.req.declared_labels.push_back_copy(l.label.name);
                }
                self.labels.push_back_copy(l.label.name);
                self.visit(l.body.cast(), fn_depth, this_fn_depth, loop_depth, switch_depth);
                self.labels.pop_back();
                return;
            }
            NodeKind::WhileStatement
            | NodeKind::DoWhileStatement
            | NodeKind::ForStatement
            | NodeKind::ForInStatement => {
                for_each_child(node, move |child: Ptr<Node>| {
                    self.visit(child, fn_depth, this_fn_depth, loop_depth.wrapping_add(1), switch_depth);
                });
                return;
            }
            NodeKind::SwitchStatement => {
                for_each_child(node, move |child: Ptr<Node>| {
                    self.visit(child, fn_depth, this_fn_depth, loop_depth, switch_depth.wrapping_add(1));
                });
                return;
            }
            _ => {}
        }
        if node.is::<{ ForOfStatement::KIND as u8 }>() {
            for_each_child(node, move |child: Ptr<Node>| {
                self.visit(child, fn_depth, this_fn_depth, loop_depth.wrapping_add(1), switch_depth);
            });
            return;
        }
        for_each_child(node, move |child: Ptr<Node>| {
            self.visit(child, fn_depth, this_fn_depth, loop_depth, switch_depth);
        });
    }

    #[inline]
    pub unsafe fn has_label(&self, name: string_view) -> bool {
        !eq_wrap_iter(find_ptr_wrap_iter(self.labels.begin(), self.labels.end(), name.p()), self.labels.end())
    }
}

impl rt::Destroy for RequirementsAnalyzer {
    #[inline(always)]
    unsafe fn destroy(this: *mut RequirementsAnalyzer) { RequirementsAnalyzer::destroy(&*this) }
}

pub unsafe fn analyze_requirements(ret: Ptr<Requirements>, node: Ptr<Node>) {
    rt::scoped!(RequirementsAnalyzer, analyzer = RequirementsAnalyzer::new());
    analyzer.analyze(ret, node);
}

pub unsafe fn compatible(req: Ptr<Requirements>, ctx: Ptr<BuilderContext>) -> bool {
    if req.has_external_label {
        return false;
    }
    for label in rt::values(req.declared_labels.begin().__i, req.declared_labels.end().__i) {
        if !eq_wrap_iter(find_ptr_wrap_iter(ctx.labels.begin(), ctx.labels.end(), label.p()), ctx.labels.end()) {
            return false;
        }
    }
    if req.needs_function && (!ctx.in_function || ctx.in_static_block || ctx.in_class_field) {
        return false;
    }
    if req.needs_async && (!ctx.in_async || ctx.in_static_block) {
        return false;
    }
    if req.needs_generator && !ctx.in_generator {
        return false;
    }
    if req.needs_break && !ctx.break_allowed() {
        return false;
    }
    if req.needs_continue && !ctx.in_loop {
        return false;
    }
    if req.needs_sloppy && ctx.strict {
        return false;
    }
    if req.needs_arguments && !ctx.has_arguments {
        return false;
    }
    if req.needs_super && !ctx.in_method {
        return false;
    }
    if req.needs_new_target && !(ctx.has_arguments || ctx.in_class_field || ctx.in_static_block) {
        return false;
    }
    true
}

/// Visits two subtrees of identical shape in parallel.
pub unsafe fn parallel_walk(a: Ptr<Node>, b: Ptr<Node>, f: impl Fn(Ptr<Node>, Ptr<Node>) + Copy) {
    if a.is_null() || b.is_null() {
        return;
    }
    f(a, b);
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, ca = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    rt::scoped!(vector<Ptr<Node>, allocator<Ptr<Node>>>, cb = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new());
    for_each_child(a, {
        let ca = ca.p();
        move |c: Ptr<Node>| {
            ca.push_back_copy(c);
        }
    });
    for_each_child(b, {
        let cb = cb.p();
        move |c: Ptr<Node>| {
            cb.push_back_copy(c);
        }
    });
    let mut i: usize = 0;
    while i < ca.size() && i < cb.size() {
        parallel_walk(*ca.index_mut(i), *cb.index_mut(i), f);
        i += 1;
    }
}

pub unsafe fn is_lexical_declaration(s: Ptr<Statement>) -> bool {
    let v = s.as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
    if !v.is_null() {
        return !matches!(v.declaration_kind, VariableKind::Var);
    }
    s.is::<{ ClassDeclaration::KIND as u8 }>()
}

pub unsafe fn is_directive(s: Ptr<Statement>) -> bool {
    let e = s.as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
    !e.is_null() && e.is_directive
}

/// True if `root` mentions a private name (`o.#p`, `#p in o`) without being
/// the class that declares it: moved anywhere else, such code is an early
/// error ("Private field must be declared in an enclosing class").
pub unsafe fn uses_private_name_of_enclosing_class(root: Ptr<Node>) -> bool {
    if root.is_class() {
        return false;
    }
    let mut found = false;
    walk(root, {
        let found = found.p();
        move |n: Ptr<Node>| -> bool {
            if *found || n.is_class() {
                // a nested class declares its own names
                return false;
            }
            if n.is::<{ PrivateIdentifier::KIND as u8 }>() {
                *found.m() = true;
            }
            true
        }
    });
    found
}

/// True if `root` contains a reference to one of `bindings`.
pub unsafe fn uses(
    b: Ptr<Builder>,
    root: Ptr<Node>,
    bindings: Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>>,
) -> bool {
    if bindings.empty() {
        return false;
    }
    rt::object!(
        FlatHashSetBinding,
        set = FlatHashSetBinding::construct::<
            __wrap_iter<Ptr<Ptr<Binding>>>,
            HashEqHash<Ptr<Binding>>,
            HashEqEq<Ptr<Binding>>,
            allocator<Ptr<Binding>>,
            true,
        >(
            bindings.begin(),
            bindings.end(),
            0,
            rt::zeroed!(HashEqHash<Ptr<Binding>>),
            rt::zeroed!(HashEqEq<Ptr<Binding>>),
            rt::zeroed!(allocator<Ptr<Binding>>)
        )
    );
    let mut found = false;
    walk(root, {
        let found = found.p();
        move |n: Ptr<Node>| -> bool {
            if *found {
                return false;
            }
            let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
            if !id.is_null()
                && b.scopes().is_reference(id)
                && raw_hash_set_2::<FlatHashSetPolicy<Ptr<Binding>>>::count(
                    &*set,
                    Ptr::to(&mut b.scopes().binding_of(id)),
                ) != 0
            {
                *found.m() = true;
            }
            !*found
        }
    });
    found
}

/// Builds a generation context at a statement slot.
pub unsafe fn context_for_slot(
    ret: Ptr<GenContext>,
    b: Ptr<Builder>,
    slot: Ptr<BuilderSlot>,
    ctx: Ptr<MutationContext>,
) {
    ret.construct(b, ctx.generators, ctx.env);
    let _gen = rt::guard(ret);
    ret.m().slot = *slot;
    {
        rt::object!(BuilderContext, t = b.context_at_slot(slot));
        ret.syntax.assign_move(t);
    }
    {
        rt::object!(vector<Variable, allocator<Variable>>, t = b.visible_at_slot(slot));
        ret.visible.assign_move(t);
    }
    core::mem::forget(_gen);
}

/// Builds a generation context at an arbitrary node.
pub unsafe fn context_for_node(ret: Ptr<GenContext>, b: Ptr<Builder>, node: Ptr<Node>, ctx: Ptr<MutationContext>) {
    ret.construct(b, ctx.generators, ctx.env);
    let _gen = rt::guard(ret);
    let enclosing = b.enclosing_statement(node);
    if !enclosing.is_null() {
        ret.m().slot = b.slot_of(enclosing);
    }
    {
        rt::object!(BuilderContext, t = b.context_at(node));
        ret.syntax.assign_move(t);
    }
    {
        rt::object!(vector<Variable, allocator<Variable>>, t = b.visible_at(node));
        ret.visible.assign_move(t);
    }
    core::mem::forget(_gen);
}

pub unsafe fn replace_anchored(b: Ptr<Builder>, old_node: Ptr<Node>, new_node: Ptr<Node>) -> Ptr<Node> {
    if old_node.start >= 0 {
        anchor(new_node, old_node.start);
    }
    if b.replace(old_node, new_node) { new_node } else { Ptr::null() }
}

pub unsafe fn describe(ret: Ptr<string>, node: Ptr<Node>) {
    print_with_spans(ret, node, Ptr::to(&mut PrintOptions { pretty: true, node_ids: false }), Ptr::null());
    let _s = rt::guard(ret);
    if ret.size() > 60 {
        rt::object!(string, t = ret.substr(0, 57));
        rt::object!(string, t_2 = add_string(t, c"...".p()));
        ret.assign_move(t_2);
    }
    for c in rt::each(ret.begin_mut().__i, ret.end_mut().__i) {
        if *c as u8 == b'\n' {
            *c.m() = b' ' as i8;
        }
    }
    core::mem::forget(_s);
}

// --- Operation mutator
// --------------------------------------------------------------

pub static OPERATION_EMPTY_STRING_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_empty_string_candidate_chance() {
    OPERATION_EMPTY_STRING_CANDIDATE_CHANCE.p().construct(
        string_view::of(c"mutators.Operation.empty_string_candidate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that an empty string literal is kept as an Operation candidate"),
    );
}

pub static OPERATION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_max_attempts() {
    OPERATION_MAX_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Operation.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"candidate nodes the Operation mutator tries before giving up"),
    );
}

pub static OPERATION_BINARY_OP_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_binary_op_attempts() {
    OPERATION_BINARY_OP_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Operation.binary_op_attempts"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"draws to find a binary operator different from the current one"),
    );
}

pub static OPERATION_PLAIN_ASSIGN_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_plain_assign_chance() {
    OPERATION_PLAIN_ASSIGN_CHANCE.p().construct(
        string_view::of(c"mutators.Operation.plain_assign_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a mutated assignment operator becomes plain `=` rather than a compound one"),
    );
}

pub static OPERATION_RANDOM_NUMBER_MAX: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_random_number_max() {
    OPERATION_RANDOM_NUMBER_MAX.p().construct(
        string_view::of(c"mutators.Operation.random_number_max"),
        1e02,
        1.0,
        1024.0,
        string_view::of(c"upper bound of the uniform random replacement for a numeric literal (0..max)"),
    );
}

pub static OPERATION_PROPERTY_NAME_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_property_name_attempts() {
    OPERATION_PROPERTY_NAME_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Operation.property_name_attempts"),
        4.0,
        1.0,
        16.0,
        string_view::of(c"draws to find a property name different from the current one"),
    );
}

pub static OPERATION_CHAR_EDIT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_operation_char_edit_chance() {
    OPERATION_CHAR_EDIT_CHANCE.p().construct(string_view::of(c"mutators.Operation.char_edit_chance"), 0.4, 0.0, 1.0, string_view::of(c"probability that a string literal gets a one-character edit (add, remove or replace) rather than a new value"));
}

/// The regular expression flags that do not change the syntax of the
/// pattern. The `u` and `v` flags do, so the mutator never toggles them.
pub static SYNTAX_NEUTRAL_REGEXP_FLAGS: rt::Const<string_view> = rt::Const::new(string_view::of(c"dgimsy"));

/// A printable ASCII character for a one-character string edit.
pub unsafe fn random_string_char(r: Ptr<Random>) -> i8 { *RANDOM_STRING_CHAR_CHARS.p().index(r.index(48)) }

pub static RANDOM_STRING_CHAR_CHARS: rt::Const<string_view> =
    rt::Const::new(string_view::of(c"abcxyzABCXYZ0189 _-.,:/\\'\"`$#@!?%&*+=<>()[]{}|~^"));

/// True if `pos` is not inside a multi-byte WTF-8 sequence of `s`.
pub unsafe fn is_char_boundary(s: Ptr<string>, pos: usize) -> bool {
    pos >= s.size() || (*s.index(pos) as u8 & 0xC0) != 0x80
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OperationMutator {
    pub base: Mutator,
}

rt::derives!(OperationMutator, base: Mutator);

impl OperationMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OperationMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Fuzzilli: OperationMutator, weight 1, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Operation".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"changes an operator, literal value or property name in place"),
            1.0,
            false,
            7,
        );
        self.m().vptr = Ptr::new(rt::table!(OPERATION_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| match n.kind {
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
                    NodeKind::StringLiteral =>
                        !(*n).cast_mut::<StringLiteral>().value.empty()
                            || r.chance(OPERATION_EMPTY_STRING_CANDIDATE_CHANCE.p().call()),
                    _ => false,
                }))
                .0
            ))
        );
        let mut attempt: i32 = 0;
        while attempt < OPERATION_MAX_ATTEMPTS.p().as_int() && !candidates.empty() {
            let node = *candidates.index_mut(r.index(candidates.size()));
            if self.mutate_node(b, node, ctx) {
                return true;
            }
            attempt += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn mutate_node(&self, b: Ptr<Builder>, node: Ptr<Node>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        let t = b.tree();
        match node.kind {
            NodeKind::BinaryExpression => {
                let e = (*node).cast_mut::<BinaryExpression>();
                if e.left.is::<{ PrivateIdentifier::KIND as u8 }>() {
                    return false;
                }
                let mut op = e.op;
                let mut i: i32 = 0;
                while i < OPERATION_BINARY_OP_ATTEMPTS.p().as_int() && op == e.op {
                    op = CodeGen::random_binary_op(r);
                    i += 1;
                }
                if matches!(op, BinaryOp::Exp)
                    && (e.left.is::<{ UnaryExpression::KIND as u8 }>()
                        || e.left.is::<{ AwaitExpression::KIND as u8 }>())
                {
                    return false;
                }
                {
                    rt::scoped!(string, t_4 = string::with_value(c"binary ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string(t_4.p(), operator_text_binary_op(e.op)));
                    rt::object!(string, t_2 = add_string(t_3, c" -> ".p()));
                    rt::object!(string, t_5 = add_string(t_2, operator_text_binary_op(op)));
                    ctx.detail.assign_move(t_5);
                }
                e.m().op = op;
                true
            }
            NodeKind::LogicalExpression => {
                let e = (*node).cast_mut::<LogicalExpression>();
                let mut op = e.op;
                while op == e.op {
                    op = CodeGen::random_logical_op(r);
                }
                // `a ?? b || c` without parentheses is an error; the printer adds
                // them when precedences mix, so this is safe.
                {
                    rt::scoped!(string, t_2 = string::with_value(c"logical ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string(t_2.p(), operator_text_logical_op(e.op)));
                    rt::object!(string, t_4 = add_string(t_3, c" -> ".p()));
                    rt::object!(string, t_5 = add_string(t_4, operator_text_logical_op(op)));
                    ctx.detail.assign_move(t_5);
                }
                e.m().op = op;
                true
            }
            NodeKind::UnaryExpression => {
                let e = (*node).cast_mut::<UnaryExpression>();
                if matches!(e.op, UnaryOp::Delete) {
                    return false;
                }
                let mut op = e.op;
                while op == e.op {
                    op = CodeGen::random_unary_op(r);
                }
                let parent = b.parent_of(node);
                if !parent.is_null()
                    && parent.is::<{ BinaryExpression::KIND as u8 }>()
                    && matches!((*parent).cast_mut::<BinaryExpression>().op, BinaryOp::Exp)
                    && (*parent).cast_mut::<BinaryExpression>().left.cast() == node
                {
                    // `-x ** 2`
                    return false;
                }
                {
                    rt::scoped!(string, t_2 = string::with_value(c"unary ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string(t_2.p(), operator_text(e.op)));
                    rt::object!(string, t_4 = add_string(t_3, c" -> ".p()));
                    rt::object!(string, t_5 = add_string(t_4, operator_text(op)));
                    ctx.detail.assign_move(t_5);
                }
                e.m().op = op;
                true
            }
            NodeKind::UpdateExpression => {
                let e = (*node).cast_mut::<UpdateExpression>();
                if r.coin() {
                    e.m().op =
                        if matches!(e.op, UpdateOp::Increment) { UpdateOp::Decrement } else { UpdateOp::Increment };
                    ctx.detail.assign_str_2(c"update operator flipped".p());
                } else {
                    e.m().prefix = !e.prefix;
                    ctx.detail.assign_str_2(c"update prefix flipped".p());
                }
                true
            }
            NodeKind::AssignmentExpression => {
                let e = (*node).cast_mut::<AssignmentExpression>();
                if !e.left.is::<{ Identifier::KIND as u8 }>() && !e.left.is::<{ MemberExpression::KIND as u8 }>() {
                    return false;
                }
                let mut op: AssignOp = if r.chance(OPERATION_PLAIN_ASSIGN_CHANCE.p().call()) {
                    AssignOp::Assign
                } else {
                    CodeGen::random_compound_assign_op(r)
                };
                if op == e.op {
                    return false;
                }
                {
                    rt::scoped!(string, t_2 = string::with_value(c"assignment ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_string(t_2.p(), operator_text_assign_op(e.op)));
                    rt::object!(string, t_4 = add_string(t_3, c" -> ".p()));
                    rt::object!(string, t_5 = add_string(t_4, operator_text_assign_op(op)));
                    ctx.detail.assign_move(t_5);
                }
                e.m().op = op;
                true
            }
            NodeKind::NumericLiteral => {
                let n = (*node).cast_mut::<NumericLiteral>();
                let mut old = n.value;
                let mut v: f64 = match r.index(8) {
                    0 => old + 1.0,
                    1 => old - 1.0,
                    2 => -old,
                    3 => old * 2.0,
                    4 => *r.pick(ctx.env.numbers()),
                    5 => r.range(0, OPERATION_RANDOM_NUMBER_MAX.p().as_int() as isize) as f64,
                    6 => old / 2.0,
                    _ => (r.next() >> 32) as f64,
                }; // Assigned on every path of the switch below.
                if v == old {
                    return false;
                }
                // Negative numbers as object keys or member names are not literals.
                let parent = b.parent_of(node);
                let is_key = !parent.is_null()
                    && ((parent.is::<{ Property::KIND as u8 }>()
                        && (*parent).cast_mut::<Property>().key.cast() == node
                        && !(*parent).cast_mut::<Property>().computed)
                        || (parent.is::<{ MethodDefinition::KIND as u8 }>()
                            && (*parent).cast_mut::<MethodDefinition>().key.cast() == node
                            && !(*parent).cast_mut::<MethodDefinition>().computed)
                        || (parent.is::<{ PropertyDefinition::KIND as u8 }>()
                            && (*parent).cast_mut::<PropertyDefinition>().key.cast() == node
                            && !(*parent).cast_mut::<PropertyDefinition>().computed));
                if is_key && (v < 0.0 || v != v || isinf_f64(v)) {
                    v = abs_f64(if v == v { v } else { 1.0 });
                }
                if is_key && isinf_f64(v) {
                    v = 1.0;
                }
                n.m().value = v;
                n.m().raw = string_view::new();
                {
                    rt::object!(string, t_2 = string_printf(c"number %g -> %g".p(), rt::va!(old, v)));
                    ctx.detail.assign_move(t_2);
                }
                true
            }
            NodeKind::BooleanLiteral => {
                let lit = (*node).cast_mut::<BooleanLiteral>();
                lit.m().value = !lit.value;
                ctx.detail.assign_str_2(c"boolean flipped".p());
                true
            }
            NodeKind::StringLiteral => {
                let s = (*node).cast_mut::<StringLiteral>();
                let parent = b.parent_of(node);
                if !parent.is_null()
                    && parent.is::<{ ExpressionStatement::KIND as u8 }>()
                    && (*parent).cast_mut::<ExpressionStatement>().is_directive
                {
                    return false;
                }
                if !parent.is_null() && parent.is::<{ ImportExpression::KIND as u8 }>() {
                    return false;
                }
                rt::scoped!(string, old = string::new_copy(s.value.p()));
                rt::scoped!(string, v = string::new());
                if r.chance(OPERATION_CHAR_EDIT_CHANCE.p().call()) {
                    // One character added, removed or replaced (Fuzzilli's
                    // OperationMutator edits strings the same way).
                    v.assign_str_str_2(old.p());
                    let pos = r.index(old.size().wrapping_add(1));
                    let action: usize = if old.empty() { 0 } else { r.index(3) };
                    if !is_char_boundary(old.p(), pos) {
                        return false;
                    }
                    if action == 0 {
                        v.insert_usize(pos, 1, random_string_char(r));
                    } else if pos >= old.size() || *old.index_mut(pos) as u8 >= 0x80 {
                        // Only ASCII characters are removed or replaced.
                        return false;
                    } else if action == 1 {
                        v.erase_usize(pos, 1);
                    } else {
                        *v.index_mut(pos).m() = random_string_char(r);
                    }
                } else {
                    match r.index(5) {
                        0 => {
                            let mut t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            v.assign_move(Ptr::to(
                                &mut rt::scoped(string::with_string_view(*r.pick(ctx.env.strings()), t_2)).0,
                            ));
                        }
                        1 => {
                            let mut t_2: allocator<i8> = rt::zeroed!(allocator<i8>);
                            v.assign_move(Ptr::to(
                                &mut rt::scoped(string::with_string_view(*r.pick(ctx.env.property_names()), t_2)).0,
                            ));
                        }
                        2 => {
                            rt::object!(string, t_2 = add::<i8, CharTraitsI8, BasicStringShortI8>(old.p(), old.p()));
                            v.assign_move(t_2);
                        }
                        3 => {
                            rt::object!(string, t_2 = old.substr(0, old.size() / 2));
                            v.assign_move(t_2);
                        }
                        _ => {
                            rt::object!(string, t_2 = add_string_copy(old.p(), c"x".p()));
                            v.assign_move(t_2);
                        }
                    }
                }
                if crate::lib::string::eq(v.p(), old.p()) {
                    return false;
                }
                s.value.assign_str_str_2(v.p());
                s.m().raw = string_view::new();
                {
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    if old.size() > 20 {
                        old.substr(t_2.p(), 0, 20);
                        add_string(t_3.p(), t_2.live(), c"...".p());
                    } else {
                        *t_3.p().m() = string::new_copy(old.p());
                    }
                    rt::object!(string, t_4 = add_str(c"string \"".p(), t_3.live()));
                    rt::object!(string, t_5 = add_string(t_4, c"\" -> \"".p()));
                    rt::temp!(t_6, string);
                    rt::temp!(t_7, string);
                    rt::object!(
                        string,
                        t_8 = add_string_string(t_5, {
                            if v.size() > 20 {
                                v.substr(t_6.p(), 0, 20);
                                add_string(t_7.p(), t_6.live(), c"...".p());
                            } else {
                                *t_7.p().m() = string::new_copy(v.p());
                            }
                            t_7.live()
                        })
                    );
                    rt::object!(string, t_9 = add_string(t_8, c"\"".p()));
                    ctx.detail.assign_move(t_9);
                }
                true
            }
            NodeKind::MemberExpression => {
                let m = (*node).cast_mut::<MemberExpression>();
                if m.computed
                    || !m.property.is::<{ Identifier::KIND as u8 }>()
                    || m.object.is::<{ Super::KIND as u8 }>()
                {
                    return false;
                }
                let mut old = (*m.property).cast_mut::<Identifier>().name;
                let mut name = old;
                // Type-directed names when the object is a known variable.
                let type_ = Builder::guess_type(m.object);
                let bt = ctx.env.for_type(type_);
                let mut i: i32 = 0;
                while i < OPERATION_PROPERTY_NAME_ATTEMPTS.p().as_int() && eq(name, old) {
                    if !bt.is_null() && r.coin() {
                        if !bt.methods.empty() && r.coin() {
                            name = r.pick(bt.methods.p()).name;
                        } else if !bt.properties.empty() {
                            name = *r.pick(bt.properties.p());
                        }
                    } else {
                        name = *r.pick(ctx.env.property_names());
                    }
                    if !is_identifier_name(name) {
                        name = old;
                    }
                    i += 1;
                }
                if eq(name, old) {
                    return false;
                }
                m.m().property = id(t, name).cast();
                {
                    rt::scoped!(string, t_2 = string::with_string_view(old, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_str(c"property .".p(), t_2.p()));
                    rt::object!(string, t_4 = add_string(t_3, c" -> .".p()));
                    rt::scoped!(string, t_5 = string::with_string_view(name, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_6 = add_string_string(t_4, t_5.p()));
                    ctx.detail.assign_move(t_6);
                }
                true
            }
            NodeKind::RegExpLiteral => {
                // Toggles one flag that does not change the pattern syntax.
                let re = (*node).cast_mut::<RegExpLiteral>();
                let flag = *SYNTAX_NEUTRAL_REGEXP_FLAGS.p().index(r.index(6));
                rt::scoped!(string, flags = string::with_string_view(re.regexp_flags, rt::zeroed!(allocator<i8>)));
                let at = flags.find_2(flag, 0);
                if at == usize::MAX {
                    flags.push_back(flag);
                } else {
                    flags.erase_usize(at, 1);
                }
                {
                    rt::scoped!(string, t_2 = string::with_string_view(re.regexp_flags, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_3 = add_str(c"regexp flags /".p(), t_2.p()));
                    rt::object!(string, t_4 = add_string(t_3, c" -> /".p()));
                    rt::object!(string, t_5 = add_string_string_copy(t_4, flags.p()));
                    ctx.detail.assign_move(t_5);
                }
                re.m().regexp_flags = t.intern(flags.to_basic_string_view());
                true
            }
            NodeKind::IfStatement => {
                // Inverts the condition (Fuzzilli: BeginIf.inverted), or removes an
                // inversion.
                let s = (*node).cast_mut::<IfStatement>();
                if s.test.is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*s.test).cast_mut::<UnaryExpression>().op, UnaryOp::Not)
                {
                    s.m().test = (*s.test).cast_mut::<UnaryExpression>().argument;
                    ctx.detail.assign_str_2(c"if condition: inversion removed".p());
                } else {
                    s.m().test = unary(t, UnaryOp::Not, s.test).cast();
                    ctx.detail.assign_str_2(c"if condition inverted".p());
                }
                b.invalidate();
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
    type_info: ptr::null(),
    slots: OperationMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Input mutator
// -------------------------------------------------------------------

pub static INPUT_SKIP_UNDEFINED_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_skip_undefined_chance() {
    INPUT_SKIP_UNDEFINED_CHANCE.p().construct(
        string_view::of(c"mutators.Input.skip_undefined_chance"),
        0.7,
        0.0,
        1.0,
        string_view::of(c"probability that a reference to `undefined` is skipped as an Input candidate"),
    );
}

pub static INPUT_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_max_attempts() {
    INPUT_MAX_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Input.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"identifier references the Input mutator tries before giving up"),
    );
}

pub static INPUT_TYPE_MISMATCH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_type_mismatch_chance() {
    INPUT_TYPE_MISMATCH_CHANCE.p().construct(
        string_view::of(c"mutators.Input.type_mismatch_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a visible variable of a different type is an acceptable replacement"),
    );
}

pub static INPUT_LITERAL_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_literal_chance() {
    INPUT_LITERAL_CHANCE.p().construct(
        string_view::of(c"mutators.Input.literal_chance"),
        0.15,
        0.0,
        1.0,
        string_view::of(c"probability that a value reference is replaced by a literal rather than another variable"),
    );
}

pub static INPUT_SUBTYPE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_input_subtype_chance() {
    INPUT_SUBTYPE_CHANCE.p().construct(string_view::of(c"mutators.Input.subtype_chance"), 0.5, 0.0, 1.0, string_view::of(c"probability that a visible variable of an object subtype (an array, a map, a function and others) is an acceptable replacement for an object"));
}

/// Types whose values are objects with a more specific behavior. A variable
/// of such a type can replace a plain object. Fuzzilli's InputMutator
/// (aware) uses subtypes the same way.
pub unsafe fn is_object_subtype(type_: JsType) -> bool {
    match type_ {
        js_type::ARRAY
        | js_type::FUNCTION
        | js_type::CLASS
        | js_type::REGEXP
        | js_type::MAP
        | js_type::SET
        | js_type::PROMISE
        | js_type::TYPED_ARRAY
        | js_type::ARRAY_BUFFER
        | js_type::DATE
        | js_type::ERROR
        | js_type::DATA_VIEW
        | js_type::SHARED_ARRAY_BUFFER
        | js_type::WEAK_MAP
        | js_type::WEAK_SET
        | js_type::WEAK_REF
        | js_type::FINALIZATION_REGISTRY
        | js_type::ITERATOR
        | js_type::DISPOSABLE_STACK
        | js_type::ASYNC_DISPOSABLE_STACK
        | js_type::TEMPORAL_INSTANT
        | js_type::TEMPORAL_DURATION
        | js_type::TEMPORAL_PLAIN_DATE
        | js_type::TEMPORAL_PLAIN_TIME
        | js_type::TEMPORAL_PLAIN_DATE_TIME
        | js_type::TEMPORAL_PLAIN_YEAR_MONTH
        | js_type::TEMPORAL_PLAIN_MONTH_DAY
        | js_type::TEMPORAL_ZONED_DATE_TIME
        | js_type::INTL_LOCALE => true,
        _ => false,
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InputMutator {
    pub base: Mutator,
}

rt::derives!(InputMutator, base: Mutator);

impl InputMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InputMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Fuzzilli: InputMutator (loose 2 + aware 1), up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Input".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"replaces a variable reference by another visible variable"),
            3.0,
            false,
            7,
        );
        self.m().vptr = Ptr::new(rt::table!(INPUT_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        let scopes = b.scopes();
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| -> bool {
                    if !n.is::<{ Identifier::KIND as u8 }>() {
                        return false;
                    }
                    let id = (*n).cast_mut::<Identifier>();
                    if !scopes.is_reference(id) {
                        return false;
                    }
                    if eq(id.name, string_view::of(c"undefined")) && r.chance(INPUT_SKIP_UNDEFINED_CHANCE.p().call()) {
                        return false;
                    }
                    !matches!(b.role_of(n), ExpressionRole::NotReplaceable)
                }))
                .0
            ))
        );
        let mut attempt: i32 = 0;
        while attempt < INPUT_MAX_ATTEMPTS.p().as_int() && !candidates.empty() {
            'next: {
                let id = (**candidates.index_mut(r.index(candidates.size()))).cast_mut::<Identifier>();
                let role = b.role_of(id.cast());
                rt::object!(vector<Variable, allocator<Variable>>, visible = b.visible_at(id.cast()));
                let binding = scopes.binding_of(id);
                let type_: JsType = if !binding.is_null() { b.guess_type_binding(binding) } else { js_type::UNKNOWN };
                rt::scoped!(
                    vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
                    options = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
                );
                for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                    if eq(v.name, id.name) {
                        continue;
                    }
                    if eq(v.name, string_view::of(c"arguments")) && {
                        rt::object!(BuilderContext, t = b.context_at(id.cast()));
                        !t.has_arguments
                    } {
                        continue;
                    }
                    if matches!(role, ExpressionRole::Target)
                        && (v.is_constant || eq(v.name, string_view::of(c"arguments")))
                    {
                        continue;
                    }
                    if type_ == js_type::UNKNOWN
                        || v.type_ == type_
                        || v.type_ == js_type::UNKNOWN
                        || (type_ == js_type::OBJECT
                            && is_object_subtype(v.type_)
                            && r.chance(INPUT_SUBTYPE_CHANCE.p().call()))
                        || r.chance(INPUT_TYPE_MISMATCH_CHANCE.p().call())
                    {
                        options.push_back_move(v);
                    }
                }
                if matches!(role, ExpressionRole::Value) && r.chance(INPUT_LITERAL_CHANCE.p().call()) {
                    // Replace by a literal of the same type instead.
                    rt::object!(GenContext, gen_ = context_for_node(b, id.cast(), ctx));
                    let cg = CodeGen::new(gen_);
                    rt::scoped!(string, old = string::with_string_view(id.name, rt::zeroed!(allocator<i8>)));
                    if !replace_anchored(b, id.cast(), cg.literal(type_).cast()).is_null() {
                        {
                            rt::object!(string, t = add_str_copy(c"input ".p(), old.p()));
                            rt::object!(string, t_2 = add_string(t, c" -> literal".p()));
                            ctx.detail.assign_move(t_2);
                        }
                        return true;
                    }
                    break 'next;
                }
                if options.empty() {
                    break 'next;
                }
                let choice = *options.index_mut(r.index(options.size()));
                // Don't create `delete name` in strict code.
                let parent = b.parent_of(id.cast());
                if !parent.is_null()
                    && parent.is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*parent).cast_mut::<UnaryExpression>().op, UnaryOp::Delete)
                {
                    break 'next;
                }
                {
                    rt::scoped!(string, t = string::with_string_view(id.name, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_str(c"input ".p(), t.p()));
                    rt::object!(string, t_3 = add_string(t_2, c" -> ".p()));
                    rt::scoped!(string, t_5 = string::with_string_view(choice.name, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_4 = add_string_string(t_3, t_5.p()));
                    ctx.detail.assign_move(t_4);
                }
                id.m().name = b.tree().intern(choice.name);
                b.invalidate();
                return true;
            }
            attempt += 1;
        }
        false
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
    type_info: ptr::null(),
    slots: InputMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Remove mutator
// -----------------------------------------------------------------

pub static REMOVE_ELEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_element_chance() {
    REMOVE_ELEMENT_CHANCE.p().construct(
        string_view::of(c"mutators.Remove.element_chance"),
        0.3,
        0.0,
        1.0,
        string_view::of(c"probability of removing an argument, element or property instead of a statement"),
    );
}

pub static REMOVE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_remove_max_attempts() {
    REMOVE_MAX_ATTEMPTS.p().construct(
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

rt::derives!(RemoveMutator, base: Mutator);

impl RemoveMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RemoveMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// No Fuzzilli counterpart: weight 0 by default (enable with
    /// --mutator-weights).
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Remove".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"removes a statement, argument, element or property"),
            0.0,
            false,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(REMOVE_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        if r.chance(REMOVE_ELEMENT_CHANCE.p().call()) && self.remove_element(b, ctx) {
            return true;
        }
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.statement_slots());
        let mut attempt: i32 = 0;
        while attempt < REMOVE_MAX_ATTEMPTS.p().as_int() && !slots.empty() {
            'next: {
                let slot = slots.index_mut(r.index(slots.size()));
                let s = slot.statement();
                if s.is_null() || is_directive(s) {
                    break 'next;
                }
                // Removing a declaration that later code still uses only produces a
                // reference_error: never do that.
                if {
                    let mut t: [Ptr<Node>; 1] = [s.cast()];
                    rt::scoped!(
                        vector<Ptr<Node>, allocator<Ptr<Node>>>,
                        t_2 = vector::from_initializer_list(initializer_list::<Ptr<Node>>::of(t.p().raw()))
                    );
                    rt::object!(
                        vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                        t_3 = b.escaping_bindings(t_2.p(), /* block_scoped_only= */ false)
                    );
                    !t_3.empty()
                } {
                    break 'next;
                }
                {
                    rt::scoped!(string, t = string::with_value(c"removed ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_string(t.p(), s.kind_name()));
                    rt::object!(string, t_3 = add_string(t_2, c" `".p()));
                    rt::object!(string, t_6 = describe(s.cast()));
                    rt::object!(string, t_5 = add_string_string(t_3, t_6));
                    rt::object!(string, t_4 = add_string(t_5, c"`".p()));
                    ctx.detail.assign_move(t_4);
                }
                b.remove(slot);
                return true;
            }
            attempt += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn remove_element(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(|n: Ptr<Node>| match n.kind {
                    NodeKind::CallExpression => !(*n).cast_mut::<CallExpression>().arguments.empty(),
                    NodeKind::NewExpression => !(*n).cast_mut::<NewExpression>().arguments.empty(),
                    NodeKind::ArrayExpression => !(*n).cast_mut::<ArrayExpression>().elements.empty(),
                    NodeKind::ObjectExpression => !(*n).cast_mut::<ObjectExpression>().properties.empty(),
                    _ => false,
                }))
                .0
            ))
        );
        if candidates.empty() {
            return false;
        }
        let node = *candidates.index_mut(r.index(candidates.size()));
        match node.kind {
            NodeKind::CallExpression => {
                let args = (*node).cast_mut::<CallExpression>().arguments.p();
                args.erase_ptr(__wrap_iter::from_ptr(args.begin_mut().add(r.index(args.size()) as isize)));
                ctx.detail.assign_str_2(c"removed call argument".p());
            }
            NodeKind::NewExpression => {
                let args = (*node).cast_mut::<NewExpression>().arguments.p();
                args.erase_ptr(__wrap_iter::from_ptr(args.begin_mut().add(r.index(args.size()) as isize)));
                ctx.detail.assign_str_2(c"removed constructor argument".p());
            }
            NodeKind::ArrayExpression => {
                let elements = (*node).cast_mut::<ArrayExpression>().elements.p();
                elements.erase_ptr(__wrap_iter::from_ptr(elements.begin_mut().add(r.index(elements.size()) as isize)));
                ctx.detail.assign_str_2(c"removed array element".p());
            }
            NodeKind::ObjectExpression => {
                let props = (*node).cast_mut::<ObjectExpression>().properties.p();
                props.erase_ptr(__wrap_iter::from_ptr(props.begin_mut().add(r.index(props.size()) as isize)));
                ctx.detail.assign_str_2(c"removed object property".p());
            }
            _ => return false,
        }
        b.invalidate();
        true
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
    type_info: ptr::null(),
    slots: RemoveMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Insert (code generation) mutator
// --------------------------------------------------

pub static INSERT_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_slot_attempts() {
    INSERT_SLOT_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Insert.slot_attempts"),
        6.0,
        1.0,
        16.0,
        string_view::of(c"slots drawn to find one with a function in scope when preferring functions"),
    );
}

pub static INSERT_EXTRA_CONTINUE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_extra_continue_chance() {
    INSERT_EXTRA_CONTINUE_CHANCE.p().construct(
        string_view::of(c"mutators.Insert.extra_continue_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability of inserting one more generator output beyond the minimum (geometric)"),
    );
}

pub static INSERT_MEMBER_SLOT_WEIGHT: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_insert_member_slot_weight() {
    INSERT_MEMBER_SLOT_WEIGHT.p().construct(string_view::of(c"mutators.Insert.member_slot_weight"), 1.0, 0.0, 1e02, string_view::of(c"weight of a member slot (class body or object literal) against a statement slot when CodeGen picks where to insert"));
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

rt::derives!(InsertMutator, base: Mutator);

impl InsertMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<InsertMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.generator_names.destroy_2();
        Mutator::destroy(self);
    }

    /// Inserts between min_count and min_count + extra_count generator outputs
    /// (geometrically distributed) at a random slot, or at the top of the
    /// program with `at_top` (the "fresh values" prefix every mutation chain
    /// starts with, after Fuzzilli's buildPrefix()). `max_simultaneous` slots
    /// may be filled per application (Fuzzilli's CodeGenMutator: 3).
    #[inline]
    pub unsafe fn construct(
        &self,
        name: Ptr<string>,
        description: string_view,
        weight: f64,
        generator_names: Ptr<vector<string, allocator<string>>>,
        prefer_functions: bool,
        min_count: i32,
        extra_count: i32,
        at_top: bool,
        max_simultaneous: i32,
        cannot_throw: bool,
    ) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::new_move(name)).0),
            description,
            weight,
            false,
            max_simultaneous,
        );
        self.m().vptr = Ptr::new(rt::table!(INSERT_MUTATOR_VTABLE));
        self.m().generator_names = vector::new_move(generator_names);
        self.m().prefer_functions = prefer_functions;
        self.m().min_count = min_count;
        self.m().extra_count = extra_count;
        self.m().at_top = at_top;
        self.m().cannot_throw = cannot_throw;
    }

    /// How many generator outputs one application inserts: min_count plus a
    /// geometrically distributed 0..extra_count.
    #[inline]
    pub unsafe fn set_insert_counts(&self, min_count: i32, extra_count: i32) -> bool {
        self.m().min_count = min_count;
        self.m().extra_count = extra_count;
        true
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        let mut slot = BuilderSlot::new();
        // Like Fuzzilli's CodeGenMutator, CodeGen also inserts into class bodies
        // and object literals: member slots compete with statement slots.
        if !self.at_top && self.generator_names.empty() && INSERT_MEMBER_SLOT_WEIGHT.p().call() > 0.0 {
            rt::object!(vector<MemberSlot, allocator<MemberSlot>>, member_slots = b.member_slots());
            if !member_slots.empty() {
                let members = INSERT_MEMBER_SLOT_WEIGHT.p().call() * member_slots.size() as f64;
                let statements: f64 = {
                    rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, t = b.insertion_slots());
                    t.size() as f64
                };
                if r.chance(members / (members + statements)) {
                    return self.insert_members(b, ctx, r.pick_mut(member_slots));
                }
            }
        }
        if self.at_top {
            rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.insertion_slots());
            for s in rt::each(slots.begin_mut().__i, slots.end_mut().__i) {
                if s.owner == b.root().cast() {
                    slot = *s;
                    break;
                }
            }
            if !slot.valid() {
                return false;
            }
        }
        let mut attempt: i32 = 0;
        while attempt < INSERT_SLOT_ATTEMPTS.p().as_int() && !self.at_top {
            {
                slot = b.random_insertion_slot();
                if !slot.valid() {
                    return false;
                }
                if !self.prefer_functions {
                    break;
                }
                rt::object!(vector<Variable, allocator<Variable>>, visible = b.visible_at_slot(slot.p()));
                if {
                    rt::object!(vector<Variable, allocator<Variable>>, t = Builder::of_type(visible, js_type::FUNCTION));
                    !t.empty()
                } {
                    break;
                }
            }
            attempt += 1;
        }
        rt::object!(GenContext, gen_ = context_for_slot(b, slot.p(), ctx));
        gen_.m().cannot_throw = self.cannot_throw;
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            out = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        gen_.m().out = out.p();
        let count =
            self.min_count.wrapping_add(r.small_count(self.extra_count, INSERT_EXTRA_CONTINUE_CHANCE.p().call()));
        rt::scoped!(string, names = string::new());
        for _ in 0..count {
            let g = self.pick_generator(gen_);
            if g.is_null() {
                break;
            }
            g.stats_mut().invocations.post_inc(0);
            let before = out.size();
            if g.cast::<FnGenerator>().generate(gen_, out.p()) && out.size() > before {
                g.stats_mut().produced.post_inc(0);
                note_generator_used(g);
                if !names.empty() {
                    names.add_assign_i8(b'+' as i8);
                }
                names.add_assign(g.name());
            } else {
                out.resize(before);
            }
        }
        if out.empty() {
            return false;
        }
        b.insert_all(slot.p(), out.p());
        {
            rt::object!(string, t = add_str_copy(c"inserted ".p(), names.p()));
            ctx.detail.assign_move(t);
        }
        true
    }

    /// Inserts the output of one member generator at `slot`.
    #[inline]
    pub unsafe fn insert_members(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>, slot: Ptr<MemberSlot>) -> bool {
        rt::object!(GenContext, gen_ = context_for_node(b, slot.owner, ctx));
        rt::scoped!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            members = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            unused = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        gen_.m().member_owner = slot.owner;
        gen_.m().member_out = members.p();
        let g = self.pick_generator(gen_);
        if g.is_null() {
            return false;
        }
        g.stats_mut().invocations.post_inc(0);
        if !g.cast::<FnGenerator>().generate(gen_, unused.p()) || members.empty() {
            return false;
        }
        g.stats_mut().produced.post_inc(0);
        note_generator_used(g);
        let mut cursor = *slot;
        for member in rt::values(members.begin_mut().__i, members.end_mut().__i) {
            b.insert_member(cursor.p(), member);
            cursor.index = cursor.index.wrapping_add(1);
        }
        {
            rt::object!(string, t = add_str_copy(c"inserted member ".p(), g.name()));
            ctx.detail.assign_move(t);
        }
        true
    }

    /// Asks the generator strategy for one generator that is applicable here
    /// and, if this mutator has a generator list, on that list.
    #[inline]
    pub unsafe fn pick_generator(&self, gen_: Ptr<GenContext>) -> Ptr<Generator> {
        let set = gen_.generators;
        let eligible = PickGeneratorClosure { this_: self.p(), gen_ };
        let index: usize = {
            rt::temp!(t, function_2<*const Generator>);
            set.selector().pick::<*mut Generator>(set.candidates(), gen_.builder.rng(), {
                t.p().construct_2(eligible);
                t.live()
            })
        };
        if index == NO_CHOICE { Ptr::null() } else { *set.candidates().index(index) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PickGeneratorClosure {
    pub this_: Ptr<InsertMutator>,
    pub gen_: Ptr<GenContext>,
}

impl PickGeneratorClosure {
    #[inline]
    pub unsafe fn call(&self, g: Ptr<Generator>) -> bool {
        if !self.this_.generator_names.empty()
            && eq_wrap_iter(
                find_ptr_wrap_iter(
                    self.this_.generator_names.begin_mut(),
                    self.this_.generator_names.end_mut(),
                    g.name(),
                ),
                self.this_.generator_names.end_mut(),
            )
        {
            return false;
        }
        g.applicable(self.gen_)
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
    type_info: ptr::null(),
    slots: InsertMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { (*p0).set_insert_counts(p1, p2) },
    },
},));

// --- Expression mutator
// -------------------------------------------------------------

pub static EXPRESSION_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_max_attempts() {
    EXPRESSION_MAX_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Expression.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"value expressions the Expression mutator tries before giving up"),
    );
}

pub static EXPRESSION_COMPLEX_CANDIDATE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_complex_candidate_chance() {
    EXPRESSION_COMPLEX_CANDIDATE_CHANCE.p().construct(
        string_view::of(c"mutators.Expression.complex_candidate_chance"),
        0.2,
        0.0,
        1.0,
        string_view::of(c"probability that a spread, template, function or class expression is kept as a candidate"),
    );
}

pub static EXPRESSION_ACCESSOR_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_chance() {
    EXPRESSION_ACCESSOR_CHANCE.p().construct(
        string_view::of(c"mutators.Expression.accessor_chance"),
        0.35,
        0.0,
        1.0,
        string_view::of(c"probability that Expression converts a property or method into a getter or setter"),
    );
}

pub static EXPRESSION_ACCESSOR_BOTH_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_both_chance() {
    EXPRESSION_ACCESSOR_BOTH_CHANCE.p().construct(
        string_view::of(c"mutators.Expression.accessor_both_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability that an Object.defineProperty accessor defines both get and set"),
    );
}

pub static EXPRESSION_ACCESSOR_GETTER_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_getter_chance() {
    EXPRESSION_ACCESSOR_GETTER_CHANCE.p().construct(
        string_view::of(c"mutators.Expression.accessor_getter_chance"),
        0.75,
        0.0,
        1.0,
        string_view::of(c"probability that a single accessor is a getter rather than a setter"),
    );
}

pub static EXPRESSION_ACCESSOR_MAX_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_expression_accessor_max_statements() {
    EXPRESSION_ACCESSOR_MAX_STATEMENTS.p().construct(
        string_view::of(c"mutators.Expression.accessor_max_statements"),
        2.0,
        0.0,
        16.0,
        string_view::of(c"most generated statements in an accessor body before returning"),
    );
}

pub unsafe fn can_move_into_accessor(expr: Ptr<Expression>) -> bool {
    if expr.is_null() {
        return true;
    }
    rt::object!(Requirements, req = analyze_requirements(expr.cast()));
    !req.needs_function
        && !req.needs_async
        && !req.needs_generator
        && !req.needs_break
        && !req.needs_continue
        && !req.needs_arguments
        && !req.needs_super
        && !req.needs_new_target
        && !req.has_external_label
}

pub unsafe fn method_can_become_returned_function(fn_: Ptr<FunctionExpression>) -> bool {
    if fn_.is_null() || fn_.base_function_data.body.is_null() {
        return false;
    }
    if {
        rt::object!(Requirements, t = analyze_requirements(fn_.base_function_data.body.base.base.p()));
        t.needs_super
    } {
        return false;
    }
    for param in rt::values(fn_.base_function_data.params.begin_mut().__i, fn_.base_function_data.params.end_mut().__i)
    {
        if !param.is_null() && {
            rt::object!(Requirements, t = analyze_requirements(param.cast()));
            t.needs_super
        } {
            return false;
        }
    }
    true
}

pub unsafe fn is_forbidden_object_accessor_key(key: Ptr<Expression>) -> bool {
    if key.is_null() || key.is::<{ PrivateIdentifier::KIND as u8 }>() {
        return true;
    }
    let id = key.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if !id.is_null() {
        return eq(id.name, string_view::of(c"__proto__"));
    }
    let s = key.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
    if !s.is_null() {
        return eq_str(s.value.p(), c"__proto__".p());
    }
    false
}

pub unsafe fn is_forbidden_class_accessor_key(key: Ptr<Expression>) -> bool {
    if key.is_null() || key.is::<{ PrivateIdentifier::KIND as u8 }>() {
        return true;
    }
    let id = key.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if !id.is_null() {
        return eq(id.name, string_view::of(c"constructor"))
            || eq(id.name, string_view::of(c"prototype"))
            || eq(id.name, string_view::of(c"__proto__"));
    }
    let s = key.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
    if !s.is_null() {
        return eq_str(s.value.p(), c"constructor".p())
            || eq_str(s.value.p(), c"prototype".p())
            || eq_str(s.value.p(), c"__proto__".p());
    }
    !key.is::<{ NumericLiteral::KIND as u8 }>()
}

pub unsafe fn is_in_pattern_or_assignment_target(b: Ptr<Builder>, node: Ptr<Node>) -> bool {
    let mut p = node;
    let mut up = b.parent_of(p);
    while !up.is_null() {
        if up.is::<{ AssignmentPattern::KIND as u8 }>() {
            if (*up).cast_mut::<AssignmentPattern>().right.cast() == p {
                break;
            }
            return true;
        }
        if up.is_pattern() {
            return true;
        }
        if up.is::<{ AssignmentExpression::KIND as u8 }>() && (*up).cast_mut::<AssignmentExpression>().left.cast() == p
        {
            return true;
        }
        if up.is::<{ ForInStatement::KIND as u8 }>() && (*up).cast_mut::<ForInStatement>().left == p {
            return true;
        }
        if up.is::<{ ForOfStatement::KIND as u8 }>() && (*up).cast_mut::<ForOfStatement>().left == p {
            return true;
        }
        p = up;
        up = b.parent_of(p);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionMutator {
    pub base: Mutator,
}

rt::derives!(ExpressionMutator, base: Mutator);

impl ExpressionMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ExpressionMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Call), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Expression".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"replaces or wraps an expression in value position"),
            0.5,
            false,
            3,
        );
        self.m().vptr = Ptr::new(rt::table!(EXPRESSION_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        if r.chance(EXPRESSION_ACCESSOR_CHANCE.p().call()) && self.mutate_accessor(b, ctx) {
            return true;
        }
        rt::object!(vector<Ptr<Expression>, allocator<Ptr<Expression>>>, candidates = b.value_expressions());
        let mut attempt: i32 = 0;
        while attempt < EXPRESSION_MAX_ATTEMPTS.p().as_int() && !candidates.empty() {
            'next: {
                let e = *candidates.index_mut(r.index(candidates.size()));
                if (e.is::<{ SpreadElement::KIND as u8 }>()
                    || e.is::<{ TemplateLiteral::KIND as u8 }>()
                    || e.is::<{ FunctionExpression::KIND as u8 }>()
                    || e.is::<{ ClassExpression::KIND as u8 }>()
                    || e.is::<{ ArrowFunctionExpression::KIND as u8 }>())
                    && !r.chance(EXPRESSION_COMPLEX_CANDIDATE_CHANCE.p().call())
                {
                    break 'next;
                }
                let parent = b.parent_of(e.cast());
                if parent.is_null() {
                    break 'next;
                }
                if parent.is::<{ ExpressionStatement::KIND as u8 }>()
                    && (*parent).cast_mut::<ExpressionStatement>().is_directive
                {
                    break 'next;
                }
                if parent.is::<{ SpreadElement::KIND as u8 }>() && !r.coin() {
                    break 'next;
                }
                let under_delete = parent.is::<{ UnaryExpression::KIND as u8 }>()
                    && matches!((*parent).cast_mut::<UnaryExpression>().op, UnaryOp::Delete);
                let exp_left = parent.is::<{ BinaryExpression::KIND as u8 }>()
                    && matches!((*parent).cast_mut::<BinaryExpression>().op, BinaryOp::Exp)
                    && (*parent).cast_mut::<BinaryExpression>().left == e;
                rt::object!(GenContext, gen_ = context_for_node(b, e.cast(), ctx));
                let mut cg = CodeGen::new(gen_);
                let type_ = Builder::guess_type(e);
                rt::scoped!(string, how = string::new());
                let replacement: Ptr<Expression>;
                match r.index(10) {
                    0 | 1 | 2 => {
                        let v = cg.variable(type_);
                        if v.is_null() || under_delete {
                            break 'next;
                        }
                        replacement = v.cast();
                        how.assign_str_2(c"variable".p());
                    }
                    3 | 4 => {
                        replacement = cg.literal(type_);
                        how.assign_str_2(c"literal".p());
                    }
                    5 | 6 => {
                        replacement = cg.expression(1);
                        how.assign_str_2(c"expression".p());
                    }
                    _ => {
                        if e.is::<{ SpreadElement::KIND as u8 }>() {
                            // `...x + 1` is not an expression
                            break 'next;
                        }
                        replacement = self.wrap(cg.p(), e, gen_, exp_left);
                        how.assign_str_2(c"wrap".p());
                    }
                }
                if replacement.is_null() {
                    break 'next;
                }
                if under_delete && replacement.is::<{ Identifier::KIND as u8 }>() {
                    break 'next;
                }
                rt::object!(string, old = describe(e.cast()));
                if replace_anchored(b, e.cast(), replacement.cast()).is_null() {
                    break 'next;
                }
                ctx.detail.assign_str_2(c"expression `".p());
                ctx.detail.add_assign(old);
                ctx.detail.add_assign_2(c"` -> ".p());
                ctx.detail.add_assign(how.p());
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
        &self,
        cg: Ptr<CodeGen>,
        e: Ptr<Expression>,
        gen_: Ptr<GenContext>,
        exp_left: bool,
    ) -> Ptr<Expression> {
        let r = cg.rng();
        let t = cg.tree();
        match r.index(14) {
            0 => binary(t, CodeGen::random_arithmetic_op(r), e, cg.value(js_type::NUMBER, 1)).cast(),
            1 => binary(t, CodeGen::random_arithmetic_op(r), cg.value(js_type::UNKNOWN, 1), e).cast(),
            2 => call(
                t,
                id(
                    t,
                    string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                        c"String".p(),
                        c"Number".p(),
                        c"Boolean".p(),
                        c"Object".p(),
                        c"BigInt".p(),
                        c"Symbol".p(),
                    ]))),
                )
                .cast(),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
            )
            .cast(),
            3 => call_method(
                t,
                id(t, string_view::of(c"Math")).cast(),
                string_view::from_value(r.pick_initializer_list(initializer_list::of(&[
                    c"abs".p(),
                    c"floor".p(),
                    c"round".p(),
                    c"sqrt".p(),
                    c"trunc".p(),
                    c"fround".p(),
                    c"sign".p(),
                ]))),
                Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
            )
            .cast(),
            4 => array(t, Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0)).cast(),
            5 => object(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[prop(
                        t,
                        string_view::of(c"x"),
                        e,
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
            6 => {
                if exp_left {
                    return Ptr::null();
                }
                unary(t, CodeGen::random_unary_op(r), e).cast()
            }
            7 => cond(t, cg.condition(1), e, cg.value(js_type::UNKNOWN, 1)).cast(),
            8 => cond(t, cg.condition(1), cg.value(js_type::UNKNOWN, 1), e).cast(),
            9 => seq(
                t,
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                        cg.value(js_type::UNKNOWN, 1),
                        e,
                    ])))
                    .0,
                ),
            )
            .cast(),
            10 => {
                if gen_.syntax.in_async && !gen_.syntax.in_static_block && !exp_left {
                    return await_(t, e).cast();
                }
                if !can_move_into_accessor(e) {
                    return Ptr::null();
                }
                call(
                    t,
                    arrow_expr(
                        t,
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        e,
                        false,
                    )
                    .cast(),
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                )
                .cast()
            }
            11 => logical(t, CodeGen::random_logical_op(r), e, cg.value(js_type::UNKNOWN, 1)).cast(),
            12 => call_method(
                t,
                id(t, string_view::of(c"JSON")).cast(),
                string_view::of(c"parse"),
                Ptr::to(
                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[call_method(
                        t,
                        id(t, string_view::of(c"JSON")).cast(),
                        string_view::of(c"stringify"),
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
                    )
                    .cast()])))
                    .0,
                ),
            )
            .cast(),
            _ => {
                let p = gen_.builder.fresh_name(string_view::of(c"x"));
                call(
                    t,
                    arrow_expr(
                        t,
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[p]))).0),
                        id(t, p).cast(),
                        false,
                    )
                    .cast(),
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[e]))).0),
                )
                .cast()
            }
        }
    }

    #[inline]
    pub unsafe fn is_accessor_candidate(b: Ptr<Builder>, n: Ptr<Node>) -> bool {
        if is_in_pattern_or_assignment_target(b, n) {
            return false;
        }
        match n.kind {
            NodeKind::AssignmentExpression => {
                let e = (*n).cast_mut::<AssignmentExpression>();
                if !matches!(e.op, AssignOp::Assign)
                    || !matches!(b.role_of(e.cast()), ExpressionRole::Value)
                    || !e.left.is::<{ MemberExpression::KIND as u8 }>()
                {
                    return false;
                }
                let m = (*e.left).cast_mut::<MemberExpression>();
                if m.optional
                    || m.object.is::<{ Super::KIND as u8 }>()
                    || m.property.is::<{ PrivateIdentifier::KIND as u8 }>()
                    || (!m.computed && !m.property.is::<{ Identifier::KIND as u8 }>())
                {
                    return false;
                }
                can_move_into_accessor(e.right)
            }
            NodeKind::Property => {
                let prop = (*n).cast_mut::<Property>();
                let parent = b.parent_of(prop.cast());
                if parent.is_null()
                    || !parent.is::<{ ObjectExpression::KIND as u8 }>()
                    || !matches!(b.role_of(parent), ExpressionRole::Value)
                    || !matches!(prop.property_kind, PropertyKind::Init)
                    || is_forbidden_object_accessor_key(prop.key)
                {
                    return false;
                }
                if prop.method {
                    return prop.value.is::<{ FunctionExpression::KIND as u8 }>()
                        && method_can_become_returned_function((*prop.value).cast_mut::<FunctionExpression>());
                }
                can_move_into_accessor(prop.value)
            }
            NodeKind::MethodDefinition => {
                let m = (*n).cast_mut::<MethodDefinition>();
                let parent = b.parent_of(m.cast());
                if parent.is_null()
                    || !parent.is::<{ ClassBody::KIND as u8 }>()
                    || !matches!(m.method_kind, MethodKind::Method)
                    || m.computed
                    || is_forbidden_class_accessor_key(m.key)
                {
                    return false;
                }
                method_can_become_returned_function(m.value)
            }
            NodeKind::PropertyDefinition => {
                let f = (*n).cast_mut::<PropertyDefinition>();
                let parent = b.parent_of(f.cast());
                if parent.is_null()
                    || !parent.is::<{ ClassBody::KIND as u8 }>()
                    || f.is_auto_accessor
                    || f.computed
                    || is_forbidden_class_accessor_key(f.key)
                {
                    return false;
                }
                can_move_into_accessor(f.value)
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn mutate_accessor(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| {
                    Self::is_accessor_candidate(b, n)
                }))
                .0
            ))
        );
        let mut attempt: i32 = 0;
        while attempt < EXPRESSION_MAX_ATTEMPTS.p().as_int() && !candidates.empty() {
            let node = *candidates.index_mut(r.index(candidates.size()));
            if self.convert_to_accessor(b, node, ctx) {
                return true;
            }
            attempt += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn convert_to_accessor(&self, b: Ptr<Builder>, node: Ptr<Node>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        let t = b.tree();
        rt::object!(GenContext, gen_ = context_for_node(b, node, ctx));
        let max_stmts = EXPRESSION_ACCESSOR_MAX_STATEMENTS.p().as_int();
        match node.kind {
            NodeKind::AssignmentExpression => {
                let e = (*node).cast_mut::<AssignmentExpression>();
                let m = (*e.left).cast_mut::<MemberExpression>();
                let key_expr: Ptr<Expression> =
                    if m.computed { m.property } else { str_(t, (*m.property).cast_mut::<Identifier>().name).cast() };
                let both = r.chance(EXPRESSION_ACCESSOR_BOTH_CHANCE.p().call());
                let has_get = both || r.chance(EXPRESSION_ACCESSOR_GETTER_CHANCE.p().call());
                let has_set = both || !has_get;
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    desc_props = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new()
                );
                if has_get {
                    rt::object!(GenContext, g_ctx = gen_.nested(true, false, false, false));
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        g_body = Ptr::to(&mut CodeGen::new(g_ctx)).body(g_ctx, n_stmts)
                    );
                    g_body.push_back_move(return_(t, e.right).cast());
                    desc_props.push_back_move(
                        method(
                            t,
                            string_view::of(c"get"),
                            function(
                                t,
                                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                                Ptr::to(&mut rt::scoped(vector::new_move(g_body)).0),
                                false,
                                false,
                            ),
                        )
                        .cast(),
                    );
                }
                if has_set {
                    let param = b.fresh_name(string_view::of(c"v"));
                    rt::object!(GenContext, s_ctx = gen_.nested(true, false, false, false));
                    s_ctx.declare(param, js_type::UNKNOWN, false);
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        s_body = Ptr::to(&mut CodeGen::new(s_ctx)).body(s_ctx, n_stmts)
                    );
                    if !has_get {
                        s_body.push_back_move(expr_stmt(t, e.right).cast());
                    }
                    desc_props.push_back_move(
                        method(
                            t,
                            string_view::of(c"set"),
                            function(
                                t,
                                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                                Ptr::to(
                                    &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0,
                                ),
                                Ptr::to(&mut rt::scoped(vector::new_move(s_body)).0),
                                false,
                                false,
                            ),
                        )
                        .cast(),
                    );
                }
                desc_props.push_back_move(
                    ast_builder::prop(t, string_view::of(c"configurable"), bool_(t, true).cast()).cast(),
                );
                desc_props.push_back_move(
                    ast_builder::prop(t, string_view::of(c"enumerable"), bool_(t, r.coin()).cast()).cast(),
                );
                let replacement = call_method(
                    t,
                    id(t, string_view::of(c"Object")).cast(),
                    string_view::of(c"defineProperty"),
                    Ptr::to(
                        &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                            m.object,
                            key_expr,
                            object(t, Ptr::to(&mut rt::scoped(vector::new_move(desc_props.p())).0)).cast(),
                        ])))
                        .0,
                    ),
                )
                .cast::<Expression>();
                rt::object!(string, old = describe(e.cast()));
                if replace_anchored(b, e.cast(), replacement.cast()).is_null() {
                    return false;
                }
                {
                    rt::object!(string, t_2 = add_str_copy(c"expression `".p(), old));
                    rt::object!(string, t_3 = add_string(t_2, c"` -> accessor defineProperty".p()));
                    ctx.detail.assign_move(t_3);
                }
                true
            }
            NodeKind::Property => {
                let prop = (*node).cast_mut::<Property>();
                rt::object!(string, old = describe(prop.cast()));
                if prop.method {
                    let fn_ = (*prop.value).cast_mut::<FunctionExpression>();
                    rt::base_after!(fn_, Expression, FunctionData).m().name = Ptr::null();
                    rt::object!(GenContext, g_ctx = gen_.nested(true, false, false, false));
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        g_body = Ptr::to(&mut CodeGen::new(g_ctx)).body(g_ctx, n_stmts)
                    );
                    g_body.push_back_move(return_(t, fn_.cast()).cast());
                    let getter = function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(g_body)).0),
                        false,
                        false,
                    );
                    if prop.start >= 0 {
                        anchor(getter.cast(), prop.start);
                    }
                    prop.m().property_kind = PropertyKind::Get;
                    prop.m().method = false;
                    prop.m().shorthand = false;
                    prop.m().value = getter.cast();
                    b.invalidate();
                    {
                        rt::object!(string, t_2 = add_str_copy(c"property `".p(), old));
                        rt::object!(string, t_3 = add_string(t_2, c"` -> getter".p()));
                        ctx.detail.assign_move(t_3);
                    }
                    return true;
                }
                if prop.key == prop.value && prop.key.is::<{ Identifier::KIND as u8 }>() {
                    prop.m().key = id(t, (*prop.key).cast_mut::<Identifier>().name).cast();
                }
                let old_val = prop.value;
                let is_get = r.chance(EXPRESSION_ACCESSOR_GETTER_CHANCE.p().call());
                let acc_fn: Ptr<FunctionExpression>;
                if is_get {
                    rt::object!(GenContext, g_ctx = gen_.nested(true, false, false, false));
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        g_body = Ptr::to(&mut CodeGen::new(g_ctx)).body(g_ctx, n_stmts)
                    );
                    g_body.push_back_move(return_(t, old_val).cast());
                    acc_fn = function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(g_body)).0),
                        false,
                        false,
                    );
                    prop.m().property_kind = PropertyKind::Get;
                } else {
                    let param = b.fresh_name(string_view::of(c"v"));
                    rt::object!(GenContext, s_ctx = gen_.nested(true, false, false, false));
                    s_ctx.declare(param, js_type::UNKNOWN, false);
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        s_body = Ptr::to(&mut CodeGen::new(s_ctx)).body(s_ctx, n_stmts)
                    );
                    if !old_val.is_null() {
                        s_body.push_back_move(expr_stmt(t, old_val).cast());
                    }
                    acc_fn = function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(s_body)).0),
                        false,
                        false,
                    );
                    prop.m().property_kind = PropertyKind::Set;
                }
                if prop.start >= 0 {
                    anchor(acc_fn.cast(), prop.start);
                }
                prop.m().shorthand = false;
                prop.m().method = false;
                prop.m().value = acc_fn.cast();
                b.invalidate();
                {
                    rt::object!(string, t_2 = add_str_copy(c"property `".p(), old));
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2,
                            (if is_get {
                                Ptr::new(rt::literal(b"` -> getter\0"))
                            } else {
                                Ptr::new(rt::literal(b"` -> setter\0"))
                            })
                            .cast()
                        )
                    );
                    ctx.detail.assign_move(t_3);
                }
                true
            }
            NodeKind::MethodDefinition => {
                let m = (*node).cast_mut::<MethodDefinition>();
                rt::object!(string, old = describe(m.cast()));
                let fn_ = m.value;
                fn_.m().base_function_data.name = Ptr::null();
                rt::object!(GenContext, g_ctx = gen_.nested(true, false, false, false));
                let n_stmts = r.range(0, max_stmts as isize) as i32;
                rt::object!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    g_body = Ptr::to(&mut CodeGen::new(g_ctx)).body(g_ctx, n_stmts)
                );
                g_body.push_back_move(return_(t, fn_.cast()).cast());
                let getter = function(
                    t,
                    string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                    Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                    Ptr::to(&mut rt::scoped(vector::new_move(g_body)).0),
                    false,
                    false,
                );
                if m.start >= 0 {
                    anchor(getter.cast(), m.start);
                }
                m.m().method_kind = MethodKind::Get;
                m.m().value = getter;
                b.invalidate();
                {
                    rt::object!(string, t_2 = add_str_copy(c"class method `".p(), old));
                    rt::object!(string, t_3 = add_string(t_2, c"` -> getter".p()));
                    ctx.detail.assign_move(t_3);
                }
                true
            }
            NodeKind::PropertyDefinition => {
                let f = (*node).cast_mut::<PropertyDefinition>();
                rt::object!(string, old = describe(f.cast()));
                let is_get = r.chance(EXPRESSION_ACCESSOR_GETTER_CHANCE.p().call());
                let mut acc_fn: Ptr<FunctionExpression> = if is_get {
                    rt::object!(GenContext, g_ctx = gen_.nested(true, false, false, false));
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    let cg = CodeGen::new(g_ctx);
                    rt::object!(vector<Ptr<Statement>, allocator<Ptr<Statement>>>, g_body = cg.body(g_ctx, n_stmts));
                    let ret_val: Ptr<Expression> =
                        if !f.value.is_null() { f.value } else { cg.value(js_type::UNKNOWN, 1) };
                    g_body.push_back_move(return_(t, ret_val).cast());
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(g_body)).0),
                        false,
                        false,
                    )
                } else {
                    let param = b.fresh_name(string_view::of(c"v"));
                    rt::object!(GenContext, s_ctx = gen_.nested(true, false, false, false));
                    s_ctx.declare(param, js_type::UNKNOWN, false);
                    let n_stmts = r.range(0, max_stmts as isize) as i32;
                    rt::object!(
                        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                        s_body = Ptr::to(&mut CodeGen::new(s_ctx)).body(s_ctx, n_stmts)
                    );
                    if !f.value.is_null() {
                        s_body.push_back_move(expr_stmt(t, f.value).cast());
                    }
                    function(
                        t,
                        string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param]))).0),
                        Ptr::to(&mut rt::scoped(vector::new_move(s_body)).0),
                        false,
                        false,
                    )
                };
                let m = class_method_expression(
                    t,
                    f.key,
                    acc_fn,
                    if is_get { MethodKind::Get } else { MethodKind::Set },
                    f.is_static,
                );
                m.m().computed = f.computed;
                if replace_anchored(b, f.cast(), m.cast()).is_null() {
                    return false;
                }
                {
                    rt::object!(string, t_2 = add_str_copy(c"class field `".p(), old));
                    rt::object!(
                        string,
                        t_3 = add_string(
                            t_2,
                            (if is_get {
                                Ptr::new(rt::literal(b"` -> getter\0"))
                            } else {
                                Ptr::new(rt::literal(b"` -> setter\0"))
                            })
                            .cast()
                        )
                    );
                    ctx.detail.assign_move(t_3);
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
        type_info: ptr::null(),
        slots: ExpressionMutatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
            mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
            runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
            set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
        },
    },));

// --- Wrap mutator
// ---------------------------------------------------------------------

pub static WRAP_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_attempts() {
    WRAP_MAX_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Wrap.max_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"statement slots the Wrap mutator tries before giving up"),
    );
}

pub static WRAP_MAX_EXTRA_STATEMENTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_max_extra_statements() {
    WRAP_MAX_EXTRA_STATEMENTS.p().construct(
        string_view::of(c"mutators.Wrap.max_extra_statements"),
        3.0,
        0.0,
        64.0,
        string_view::of(c"most statements after the first that one wrapper encloses"),
    );
}

pub static WRAP_EXTRA_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_wrap_extra_statement_chance() {
    WRAP_EXTRA_STATEMENT_CHANCE.p().construct(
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

rt::derives!(WrapMutator, base: Mutator);

impl WrapMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<WrapMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Wrap".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"wraps statements in a loop, if, try, label or IIFE"),
            0.0,
            false,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(WRAP_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.statement_slots());
        let mut attempt: i32 = 0;
        while attempt < WRAP_MAX_ATTEMPTS.p().as_int() && !slots.empty() {
            'next: {
                let slot = *slots.index_mut(r.index(slots.size()));
                let first = slot.statement();
                if first.is_null() || is_directive(first) {
                    break 'next;
                }
                // A run of 1..4 statements.
                let mut count: usize = 1usize.wrapping_add(
                    r.small_count(WRAP_MAX_EXTRA_STATEMENTS.p().as_int(), WRAP_EXTRA_STATEMENT_CHANCE.p().call())
                        as usize,
                );
                count = count.min(slot.list.size().wrapping_sub(slot.index));
                rt::scoped!(
                    vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                    run = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
                );
                rt::scoped!(Requirements, req = Requirements::new());
                for i in 0..count {
                    let s = *slot.list.index_mut(slot.index.wrapping_add(i));
                    if is_directive(s) {
                        break;
                    }
                    rt::object!(Requirements, sr = analyze_requirements(s.cast()));
                    req.needs_function |= sr.needs_function;
                    req.needs_async |= sr.needs_async;
                    req.needs_generator |= sr.needs_generator;
                    req.needs_break |= sr.needs_break;
                    req.needs_continue |= sr.needs_continue;
                    req.needs_sloppy |= sr.needs_sloppy;
                    req.needs_arguments |= sr.needs_arguments;
                    req.needs_super |= sr.needs_super;
                    req.needs_new_target |= sr.needs_new_target;
                    req.has_external_label |= sr.has_external_label;
                    run.push_back_copy(s);
                }
                if run.empty() {
                    break 'next;
                }
                // Moving block-scoped declarations into a block hides them from the
                // code that uses them; `var`s survive every wrapper except the IIFE.
                rt::scoped!(
                    vector<Ptr<Node>, allocator<Ptr<Node>>>,
                    run_nodes =
                        vector::<Ptr<Node>, allocator<Ptr<Node>>>::with_first_first_3(run.begin_mut(), run.end_mut())
                );
                if {
                    rt::object!(
                        vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                        t = b.escaping_bindings(run_nodes.p(), /* block_scoped_only= */ true)
                    );
                    !t.empty()
                } {
                    break 'next;
                }
                let vars_escape: bool = {
                    rt::object!(
                        vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                        t = b.escaping_bindings(run_nodes.p(), /* block_scoped_only= */ false)
                    );
                    !t.empty()
                };
                let t = b.tree();
                rt::object!(GenContext, gen_ = context_for_slot(b, slot.p(), ctx));
                let cg = CodeGen::new(gen_);
                rt::scoped!(string, how = string::new());
                let wrapper: Ptr<Statement>;
                match r.index(8) {
                    0 | 1 => {
                        let counter = b.fresh_name(string_view::of(c"i"));
                        wrapper = counted_loop(
                            t,
                            counter,
                            num(t, *MUTATE_COUNTS.p().cast::<f64>().add(r.index(7))).cast(),
                            block(t, Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0)).cast(),
                        )
                        .cast();
                        how.assign_str_2(c"loop".p());
                    }
                    2 => {
                        wrapper = if_(
                            t,
                            cg.condition(1),
                            block(t, Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0)).cast(),
                            Ptr::null(),
                        )
                        .cast();
                        how.assign_str_2(c"if".p());
                    }
                    3 => {
                        wrapper = try_(
                            t,
                            Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0),
                            b.fresh_name(string_view::of(c"e")),
                            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                            Ptr::null(),
                        )
                        .cast();
                        how.assign_str_2(c"try".p());
                    }
                    4 => {
                        rt::scoped!(
                            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                            finalizer = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
                        );
                        wrapper = try_(
                            t,
                            Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0),
                            string_view::new(),
                            Ptr::to(&mut rt::scoped(vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()).0),
                            finalizer.p(),
                        )
                        .cast();
                        how.assign_str_2(c"try-finally".p());
                    }
                    5 => {
                        let label = b.fresh_name(string_view::of(c"L"));
                        wrapper =
                            labeled(t, label, block(t, Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0)).cast())
                                .cast();
                        how.assign_str_2(c"label".p());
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
                            Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                            Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0),
                            req.needs_async,
                        )
                        .cast::<Expression>();
                        wrapper = expr_stmt(
                            t,
                            call(
                                t,
                                fn_,
                                Ptr::to(
                                    &mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0,
                                ),
                            )
                            .cast(),
                        )
                        .cast();
                        how.assign_str_2(c"iife".p());
                    }
                    _ => {
                        let e = b.fresh_name(string_view::of(c"e"));
                        wrapper = for_of(
                            t,
                            VariableKind::Const,
                            e,
                            cg.array_literal(1),
                            block(t, Ptr::to(&mut rt::scoped(vector::new_copy(run.p())).0)).cast(),
                            false,
                        )
                        .cast();
                        how.assign_str_2(c"for-of".p());
                    }
                }
                // Replace the run by the wrapper.
                slot.list.erase_wrap_iter(
                    __wrap_iter::from_ptr(slot.list.begin_mut().add(slot.index as isize)),
                    __wrap_iter::from_ptr(slot.list.begin_mut().add(slot.index.wrapping_add(run.size()) as isize)),
                );
                b.invalidate();
                b.insert(slot.p(), wrapper);
                {
                    rt::temp!(t_2, string);
                    to_string_usize(t_2.p().raw(), run.size());
                    rt::object!(string, t_5 = add_str(c"wrapped ".p(), t_2.live()));
                    rt::object!(string, t_4 = add_string(t_5, c" statement(s) in ".p()));
                    rt::object!(string, t_3 = add_string_string_copy(t_4, how.p()));
                    ctx.detail.assign_move(t_3);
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
    type_info: ptr::null(),
    slots: WrapMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Duplicate / Reorder
// ------------------------------------------------------------------

pub static DUPLICATE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_duplicate_max_attempts() {
    DUPLICATE_MAX_ATTEMPTS.p().construct(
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

rt::derives!(DuplicateMutator, base: Mutator);

impl DuplicateMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<DuplicateMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Duplicate".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"duplicates a statement"),
            0.0,
            false,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(DUPLICATE_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.statement_slots());
        let mut attempt: i32 = 0;
        while attempt < DUPLICATE_MAX_ATTEMPTS.p().as_int() && !slots.empty() {
            'next: {
                let slot = *slots.index_mut(r.index(slots.size()));
                let s = slot.statement();
                if s.is_null() || is_directive(s) || is_lexical_declaration(s) {
                    break 'next;
                }
                if s.is::<{ FunctionDeclaration::KIND as u8 }>() {
                    // Duplicate function declarations are only fine in sloppy
                    // function/script scope.
                    rt::object!(BuilderContext, c = b.context_at_slot(slot.p()));
                    let function_body = slot.owner.is::<{ BlockStatement::KIND as u8 }>()
                        && !b.parent_of(slot.owner).is_null()
                        && b.parent_of(slot.owner).is_function();
                    if c.strict || !(slot.owner.is::<{ Program::KIND as u8 }>() || function_body) {
                        break 'next;
                    }
                }
                let copy = (*b.tree()).clone_node(s);
                let mut where_ = slot;
                where_.index = if r.coin() {
                    slot.index.wrapping_add(1)
                } else {
                    r.range((slot.index as isize).wrapping_add(1), slot.list.size() as isize) as usize
                };
                b.insert(where_.p(), copy);
                {
                    rt::scoped!(string, t = string::with_value(c"duplicated ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_4 = add_string(t.p(), s.kind_name()));
                    rt::object!(string, t_3 = add_string(t_4, c" `".p()));
                    rt::object!(string, t_5 = describe(s.cast()));
                    rt::object!(string, t_2 = add_string_string(t_3, t_5));
                    rt::object!(string, t_6 = add_string(t_2, c"`".p()));
                    ctx.detail.assign_move(t_6);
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
    type_info: ptr::null(),
    slots: DuplicateMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

pub static REORDER_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_reorder_max_attempts() {
    REORDER_MAX_ATTEMPTS.p().construct(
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

rt::derives!(ReorderMutator, base: Mutator);

impl ReorderMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ReorderMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// No Fuzzilli counterpart: weight 0 by default.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Reorder".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"swaps two adjacent statements"),
            0.0,
            false,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(REORDER_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = b.statement_slots());
        let mut attempt: i32 = 0;
        while attempt < REORDER_MAX_ATTEMPTS.p().as_int() && !slots.empty() {
            'next: {
                let slot = *slots.index_mut(r.index(slots.size()));
                if slot.index.wrapping_add(1) >= slot.list.size() {
                    break 'next;
                }
                let a = *slot.list.index_mut(slot.index);
                let c = *slot.list.index_mut(slot.index.wrapping_add(1));
                if is_directive(a) || is_directive(c) {
                    break 'next;
                }
                // Do not move a declaration past a use of it (TDZ, undefined values).
                if {
                    rt::temp!(t, vector<Ptr<Node>, allocator<Ptr<Node>>>);
                    rt::temp!(t_4, vector<Ptr<Binding>, allocator<Ptr<Binding>>>);
                    let mut t_5 = rt::room!([Ptr<Node>; 1]);
                    let mut t_3: [Ptr<Node>; 1] = [a.cast()];
                    *t.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Node>>::of(t_3.p().raw()));
                    b.escaping_bindings(t_4.p(), t.live(), false);
                    uses(b, c.cast(), t_4.live()) || {
                        t_5 = [c.cast()];
                        rt::scoped!(
                            vector<Ptr<Node>, allocator<Ptr<Node>>>,
                            t_6 = vector::from_initializer_list(initializer_list::<Ptr<Node>>::of(t_5.p().raw()))
                        );
                        rt::object!(
                            vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                            t_2 = b.escaping_bindings(t_6.p(), false)
                        );
                        uses(b, a.cast(), t_2)
                    }
                } {
                    break 'next;
                }
                swap_mut(slot.list.index_mut(slot.index), slot.list.index_mut(slot.index.wrapping_add(1)));
                b.invalidate();
                {
                    rt::scoped!(string, t = string::with_value(c"swapped ".p(), rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_string(t.p(), a.kind_name()));
                    rt::object!(string, t_3 = add_string(t_2, c" and ".p()));
                    rt::object!(string, t_4 = add_string(t_3, c.kind_name()));
                    ctx.detail.assign_move(t_4);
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
    type_info: ptr::null(),
    slots: ReorderMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Call mutator
// ------------------------------------------------------------------------

pub static CALL_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_call_max_attempts() {
    CALL_MAX_ATTEMPTS.p().construct(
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

rt::derives!(CallMutator, base: Mutator);

impl CallMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CallMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Closest Fuzzilli counterpart: PropertyAccessorMutator (weight 1, shared
    /// with Expression), up to 3 simultaneous.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Call".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"adds/removes/spreads arguments, swaps callees, call <-> new"),
            0.5,
            false,
            3,
        );
        self.m().vptr = Ptr::new(rt::table!(CALL_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        let r = b.rng();
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = b.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(|n: Ptr<Node>| -> bool {
                    let c = n.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
                    if !c.is_null() {
                        return !c.callee.is::<{ Super::KIND as u8 }>() && !c.optional;
                    }
                    n.is::<{ NewExpression::KIND as u8 }>()
                }))
                .0
            ))
        );
        let mut attempt: i32 = 0;
        while attempt < CALL_MAX_ATTEMPTS.p().as_int() && !candidates.empty() {
            'next: {
                let node = *candidates.index_mut(r.index(candidates.size()));
                let parent = b.parent_of(node);
                if parent.is_null() {
                    break 'next;
                }
                if parent.is::<{ ChainExpression::KIND as u8 }>() {
                    break 'next;
                }
                rt::object!(GenContext, gen_ = context_for_node(b, node, ctx));
                let cg = CodeGen::new(gen_);
                let t = b.tree();
                let args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> =
                    if node.is::<{ CallExpression::KIND as u8 }>() {
                        (*node).cast_mut::<CallExpression>().arguments.p()
                    } else {
                        (*node).cast_mut::<NewExpression>().arguments.p()
                    };
                let callee: Ptr<Ptr<Expression>> = if node.is::<{ CallExpression::KIND as u8 }>() {
                    (*node).cast_mut::<CallExpression>().callee.p()
                } else {
                    (*node).cast_mut::<NewExpression>().callee.p()
                };
                match r.index(6) {
                    0 | 1 => {
                        let at = r.index(args.size().wrapping_add(1));
                        args.insert(
                            __wrap_iter::from_ptr(args.begin_mut().add(at as isize)),
                            Ptr::to(&mut cg.value(js_type::UNKNOWN, 1)),
                        );
                        ctx.detail.assign_str_2(c"added argument".p());
                    }
                    2 => {
                        if args.empty() {
                            break 'next;
                        }
                        let at = r.index(args.size());
                        let old = *args.index_mut(at);
                        if old.is::<{ SpreadElement::KIND as u8 }>() {
                            break 'next;
                        }
                        {
                            let mut t_3 = rt::room!([Ptr<Expression>; 1]);
                            rt::temp!(t_2, vector<Ptr<Expression>, allocator<Ptr<Expression>>>);
                            *args.index_mut(at).m() = if r.coin() {
                                t_3 = [old];
                                *t_2.p().m() = vector::from_initializer_list(initializer_list::<Ptr<Expression>>::of(
                                    t_3.p().raw(),
                                ));
                                spread(t, array(t, t_2.live()).cast()).cast()
                            } else {
                                cg.value(js_type::UNKNOWN, 1)
                            };
                        }
                        ctx.detail.assign_str_2(c"replaced argument".p());
                    }
                    3 => {
                        let mut f = cg.variable(js_type::FUNCTION);
                        if f.is_null() {
                            f = cg.variable(js_type::CLASS);
                        }
                        if f.is_null() {
                            break 'next;
                        }
                        if (*callee).is::<{ Identifier::KIND as u8 }>()
                            && eq((*(*callee)).cast_mut::<Identifier>().name, f.name)
                        {
                            break 'next;
                        }
                        {
                            rt::scoped!(string, t_2 = string::with_string_view(f.name, rt::zeroed!(allocator<i8>)));
                            rt::object!(string, t_3 = add_str(c"callee -> ".p(), t_2.p()));
                            ctx.detail.assign_move(t_3);
                        }
                        *callee.m() = f.cast();
                    }
                    4 => {
                        // call <-> new
                        if node.is::<{ CallExpression::KIND as u8 }>() {
                            if (*callee).is::<{ MemberExpression::KIND as u8 }>()
                                && (*(*callee)).cast_mut::<MemberExpression>().optional
                            {
                                break 'next;
                            }
                            if (*callee).is::<{ ChainExpression::KIND as u8 }>()
                                || (*callee).is::<{ ArrowFunctionExpression::KIND as u8 }>()
                            {
                                break 'next;
                            }
                            let n = make(t, *callee, Ptr::to(&mut rt::scoped(vector::new_copy(args)).0));
                            if replace_anchored(b, node, n.base.base.p()).is_null() {
                                break 'next;
                            }
                            ctx.detail.assign_str_2(c"call -> new".p());
                        } else {
                            let c = call(t, *callee, Ptr::to(&mut rt::scoped(vector::new_copy(args)).0));
                            if replace_anchored(b, node, c.base.base.p()).is_null() {
                                break 'next;
                            }
                            ctx.detail.assign_str_2(c"new -> call".p());
                        }
                        return true;
                    }
                    _ => {
                        if !node.is::<{ CallExpression::KIND as u8 }>() {
                            break 'next;
                        }
                        // f(args) -> f.call(thisArg, args) / Reflect.apply
                        rt::scoped!(
                            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                            new_args = vector::from_initializer_list(initializer_list::of(&[cg.object_like()]))
                        );
                        new_args.insert_copy_with_last(
                            __wrap_iter::from_ptr(new_args.end_mut()),
                            args.begin_mut(),
                            args.end_mut(),
                        );
                        let c = call_method(
                            t,
                            *callee,
                            if r.coin() { string_view::of(c"call") } else { string_view::of(c"bind") },
                            Ptr::to(&mut rt::scoped(vector::new_move(new_args.p())).0),
                        );
                        if replace_anchored(b, node, c.base.base.p()).is_null() {
                            break 'next;
                        }
                        ctx.detail.assign_str_2(c"call -> .call/.bind".p());
                        return true;
                    }
                }
                b.invalidate();
                return true;
            }
            attempt += 1;
        }
        false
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
    type_info: ptr::null(),
    slots: CallMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Splice mutator
// ---------------------------------------------------------------------

pub static SPLICE_MIN_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_min_donor_nodes() {
    SPLICE_MIN_DONOR_NODES.p().construct(
        string_view::of(c"mutators.Splice.min_donor_nodes"),
        2.0,
        1.0,
        1024.0,
        string_view::of(c"fewest AST nodes a donor statement must have to be spliced"),
    );
}

pub static SPLICE_MAX_DONOR_NODES: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_donor_nodes() {
    SPLICE_MAX_DONOR_NODES.p().construct(
        string_view::of(c"mutators.Splice.max_donor_nodes"),
        4e02,
        1.0,
        4096.0,
        string_view::of(c"most AST nodes a donor statement may have to be spliced"),
    );
}

pub static SPLICE_MAX_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_max_attempts() {
    SPLICE_MAX_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Splice.max_attempts"),
        6.0,
        1.0,
        16.0,
        string_view::of(c"donor statements the Splice mutator tries before giving up"),
    );
}

pub static SPLICE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_slot_attempts() {
    SPLICE_SLOT_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Splice.slot_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"insertion slots drawn to find one compatible with the donor statement"),
    );
}

pub static SPLICE_ANY_TYPE_REWIRE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_any_type_rewire_chance() {
    SPLICE_ANY_TYPE_REWIRE_CHANCE.p().construct(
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
    SPLICE_SLICE_CHANCE.p().construct(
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
    SPLICE_MAX_SLICE_STATEMENTS.p().construct(
        string_view::of(c"mutators.Splice.max_slice_statements"),
        3.0,
        0.0,
        16.0,
        string_view::of(c"most preceding statements from the donor block included in a slice"),
    );
}

pub static SPLICE_MUTATING_STATEMENT_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_splice_mutating_statement_chance() {
    SPLICE_MUTATING_STATEMENT_CHANCE.p().construct(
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

rt::derives!(SpliceMutator, base: Mutator);

impl SpliceMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<SpliceMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Fuzzilli: SpliceMutator, weight 2, up to 7 simultaneous.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Splice".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"copies a statement from another program and rewires its inputs"),
            2.0,
            true,
            7,
        );
        self.m().vptr = Ptr::new(rt::table!(SPLICE_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        if eq_value_ptrrtcvoid(ctx.partner, Ptr::null()) {
            return false;
        }
        let r = b.rng();
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, donor_tree = ctx.partner.arrow().copy_tree());
        let mut donor_rng = r.fork();
        rt::object!(donor = Builder::construct(donor_tree.get(), donor_rng.p()));
        rt::object!(
            vector<Ptr<Node>, allocator<Ptr<Node>>>,
            candidates = donor.collect(Ptr::to(
                &mut rt::scoped::<function_2<*mut Node>>(rt::function!(move |n: Ptr<Node>| -> bool {
                    if !n.is_statement() {
                        return false;
                    }
                    let s = (*n).cast_mut::<Statement>();
                    if is_directive(s)
                        || s.is::<{ EmptyStatement::KIND as u8 }>()
                        || s.is::<{ BreakStatement::KIND as u8 }>()
                        || s.is::<{ ContinueStatement::KIND as u8 }>()
                        || s.is::<{ ReturnStatement::KIND as u8 }>()
                        || s.is::<{ DebuggerStatement::KIND as u8 }>()
                    {
                        return false;
                    }
                    // Loop heads (`for (const e of ...)`) are declarations without
                    // initializers: not statements on their own.
                    if s.is::<{ VariableDeclaration::KIND as u8 }>() {
                        let parent = donor.parent_of(n);
                        if !parent.is_null()
                            && (parent.is::<{ ForStatement::KIND as u8 }>()
                                || parent.is::<{ ForInStatement::KIND as u8 }>()
                                || parent.is::<{ ForOfStatement::KIND as u8 }>())
                        {
                            return false;
                        }
                    }
                    // Code using a private name of its class cannot leave it.
                    if uses_private_name_of_enclosing_class(n) {
                        return false;
                    }
                    let size = count_nodes(n);
                    let min_nodes = SPLICE_MIN_DONOR_NODES.p().as_int() as usize;
                    let max_nodes = SPLICE_MAX_DONOR_NODES.p().as_int() as usize;
                    size >= min_nodes && size <= max_nodes
                }))
                .0
            ))
        );
        if candidates.empty() {
            return false;
        }
        let mut attempt: i32 = 0;
        while attempt < SPLICE_MAX_ATTEMPTS.p().as_int() {
            'next: {
                let donor_node = *candidates.index_mut(r.index(candidates.size()));
                rt::object!(Requirements, req = analyze_requirements(donor_node));
                // Find a compatible insertion slot.
                let mut slot = BuilderSlot::new();
                let mut found = false;
                let mut i: i32 = 0;
                while i < SPLICE_SLOT_ATTEMPTS.p().as_int() {
                    slot = b.random_insertion_slot();
                    if !slot.valid() {
                        return false;
                    }
                    if {
                        rt::object!(BuilderContext, t = b.context_at_slot(slot.p()));
                        compatible(req, t)
                    } {
                        found = true;
                        break;
                    }
                    i += 1;
                }
                if !found {
                    break 'next;
                }
                if self.splice(b, donor, (*donor_node).cast_mut::<Statement>(), slot.p(), ctx) {
                    return true;
                }
            }
            attempt += 1;
        }
        false
    }

    #[inline]
    pub unsafe fn splice(
        &self,
        b: Ptr<Builder>,
        donor: Ptr<Builder>,
        donor_stmt: Ptr<Statement>,
        slot: Ptr<BuilderSlot>,
        ctx: Ptr<MutationContext>,
    ) -> bool {
        let r = b.rng();
        let t = b.tree();
        let donor_scopes = donor.scopes();
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            slice = vector::from_initializer_list(initializer_list::of(&[donor_stmt]))
        );
        let max_extra = SPLICE_MAX_SLICE_STATEMENTS.p().as_int();
        if max_extra > 0 && r.chance(SPLICE_SLICE_CHANCE.p().call()) {
            let donor_slot = donor.slot_of(donor_stmt);
            if donor_slot.valid() && donor_slot.index > 0 {
                rt::object!(BuilderContext, dest_ctx = b.context_at_slot(slot));
                let max_nodes = SPLICE_MAX_DONOR_NODES.p().as_int() as usize;
                let mut idx = donor_slot.index;
                while idx > 0 && (slice.size() as i32).wrapping_sub(1) < max_extra {
                    rt::scoped!(FlatHashSetNode, slice_nodes = FlatHashSetNode::new());
                    for s in rt::values(slice.begin_mut().__i, slice.end_mut().__i) {
                        let slice_nodes = slice_nodes.p();
                        walk(s.cast(), move |n: Ptr<Node>| -> bool {
                            raw_hash_set_2::<FlatHashSetPolicy<Ptr<Node>>>::insert_0::<Ptr<Node>, ()>(
                                &*slice_nodes,
                                n.p(),
                            );
                            true
                        });
                    }
                    rt::scoped!(FlatHashSetBinding, needed = FlatHashSetBinding::new());
                    for s in rt::values(slice.begin_mut().__i, slice.end_mut().__i) {
                        let slice_nodes = slice_nodes.p();
                        let needed = needed.p();
                        walk(s.cast(), move |n: Ptr<Node>| -> bool {
                            let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                            if !id.is_null() {
                                let binding = donor_scopes.binding_of(id);
                                if !binding.is_null() && !eq(binding.name, string_view::of(c"arguments")) {
                                    let mut declared_in_slice = false;
                                    for d in rt::values(
                                        binding.declarations.begin_mut().__i,
                                        binding.declarations.end_mut().__i,
                                    ) {
                                        if raw_hash_set_2::<FlatHashSetPolicy<Ptr<Node>>>::count(&*slice_nodes, d.p())
                                            != 0
                                        {
                                            declared_in_slice = true;
                                            break;
                                        }
                                    }
                                    if !declared_in_slice {
                                        needed.insert::<Ptr<Binding>, Ptr<Binding>, ()>(binding);
                                    }
                                }
                            }
                            true
                        });
                    }
                    if needed.empty() {
                        break;
                    }
                    idx -= 1;
                    let prev = *donor_slot.list.index_mut(idx);
                    if is_directive(prev)
                        || prev.is::<{ EmptyStatement::KIND as u8 }>()
                        || prev.is::<{ BreakStatement::KIND as u8 }>()
                        || prev.is::<{ ContinueStatement::KIND as u8 }>()
                        || prev.is::<{ ReturnStatement::KIND as u8 }>()
                        || prev.is::<{ DebuggerStatement::KIND as u8 }>()
                    {
                        continue;
                    }
                    let vd = prev.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
                    if !vd.is_null() {
                        if matches!(vd.declaration_kind, VariableKind::Using | VariableKind::AwaitUsing) {
                            continue;
                        }
                    }
                    if uses_private_name_of_enclosing_class(prev.cast()) || count_nodes(prev.cast()) > max_nodes || {
                        rt::object!(Requirements, t_2 = analyze_requirements(prev.cast()));
                        !compatible(t_2, dest_ctx)
                    } {
                        continue;
                    }
                    let mut declares_needed = false;
                    let mut uses_needed = false;
                    walk(prev.cast(), {
                        let needed = needed.p();
                        let declares_needed = declares_needed.p();
                        let uses_needed = uses_needed.p();
                        move |n: Ptr<Node>| -> bool {
                            let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                            if !id.is_null() {
                                let binding = donor_scopes.binding_of(id);
                                if !binding.is_null() && needed.count(binding.p()) != 0 {
                                    if !eq_wrap_iter(
                                        find_wrap_iter::<_, _, *mut Identifier>(
                                            binding.declarations.begin_mut(),
                                            binding.declarations.end_mut(),
                                            id.p(),
                                        ),
                                        binding.declarations.end_mut(),
                                    ) {
                                        *declares_needed.m() = true;
                                    } else {
                                        *uses_needed.m() = true;
                                    }
                                }
                            }
                            true
                        }
                    });
                    if declares_needed || (uses_needed && r.chance(SPLICE_MUTATING_STATEMENT_CHANCE.p().call())) {
                        slice.insert_copy(__wrap_iter::from_ptr(slice.begin_mut()), prev.p());
                    }
                }
            }
        }
        // Nodes inside the donor slice.
        rt::scoped!(FlatHashSetNode, inside = FlatHashSetNode::new());
        for s in rt::values(slice.begin_mut().__i, slice.end_mut().__i) {
            let inside = inside.p();
            walk(s.cast(), move |n: Ptr<Node>| -> bool {
                raw_hash_set_2::<FlatHashSetPolicy<Ptr<Node>>>::insert_0::<Ptr<Node>, ()>(&*inside, n.p());
                true
            });
        }
        // Clone and map donor nodes to clone nodes.
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            clones = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        clones.reserve(slice.size());
        rt::scoped!(FlatHashMapNode, to_clone = FlatHashMapNode::new());
        let mut total_nodes: usize = 0;
        for s in rt::values(slice.begin_mut().__i, slice.end_mut().__i) {
            let clone = (*t).clone_node(s);
            clones.push_back_copy(clone);
            let to_clone = to_clone.p();
            parallel_walk(s.cast(), clone.cast(), move |a: Ptr<Node>, c: Ptr<Node>| {
                *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>>::index_flat_hash_map_policy::<Ptr<Node>, Ptr<Node>, Ptr<Node>, RawHashSetIteratorNode>(&*to_clone, a.p()).m() = c;
            });
            total_nodes = total_nodes.wrapping_add(count_nodes(s.cast()));
        }
        // Classify bindings touched by the donor. They are collected in the
        // order of their first occurrence in the (source-ordered) walk so that
        // the renaming below is deterministic for a given seed.
        rt::scoped!(
            vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
            internal = vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::new()
        );
        rt::scoped!(
            vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
            external = vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::new()
        );
        rt::scoped!(FlatHashSetBinding, seen = FlatHashSetBinding::new());
        for s in rt::values(slice.begin_mut().__i, slice.end_mut().__i) {
            let seen = seen.p();
            let inside = inside.p();
            let internal = internal.p();
            let external = external.p();
            walk(s.cast(), move |n: Ptr<Node>| -> bool {
                let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    let binding = donor_scopes.binding_of(id);
                    if binding.is_null() || !seen.insert::<Ptr<Binding>, Ptr<Binding>, ()>(binding).second {
                        return true;
                    }
                    let mut declared_inside = false;
                    for d in rt::values(binding.declarations.begin_mut().__i, binding.declarations.end_mut().__i) {
                        if raw_hash_set_2::<FlatHashSetPolicy<Ptr<Node>>>::count(&*inside, d.p()) != 0 {
                            declared_inside = true;
                        }
                    }
                    (if declared_inside { internal } else { external }).push_back_copy(binding);
                }
                true
            });
        }
        // Names in the destination and in the donor must not collide with fresh
        // names.
        b.reserve_names(donor_scopes.all_names());
        let dest_names = b.scopes().all_names();
        rt::object!(
            FlatHashSetStringView,
            used_names = FlatHashSetStringView::construct::<
                raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
                Ptr<StringHash>,
                Ptr<StringEq>,
                Ptr<allocator<string_view>>,
                false,
            >(
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(&*dest_names),
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(&*dest_names),
                0,
                Ptr::to(&mut rt::zeroed!(StringHash)),
                Ptr::to(&mut rt::zeroed!(StringEq)),
                Ptr::to(&mut rt::zeroed!(allocator<string_view>))
            )
        );
        rt::object!(vector<Variable, allocator<Variable>>, visible = b.visible_at_slot(slot));
        let to_clone = to_clone.p();
        let rename = move |binding: Ptr<Binding>, new_name: string_view| {
            let interned = t.intern(new_name);
            for d in rt::values(binding.declarations.begin_mut().__i, binding.declarations.end_mut().__i) {
                let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>::find_mut::<
                    Ptr<Identifier>,
                    map_slot_type<Ptr<Node>, Ptr<Node>>,
                    HashEqHash<Ptr<Node>>,
                >(&*to_clone, d.p());
                if ne_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>::end_mut::<
                        map_slot_type<Ptr<Node>, Ptr<Node>>,
                    >(&*to_clone)),
                ) {
                    (*it.arrow().second).cast_mut::<Identifier>().m().name = interned;
                }
            }
            for ref_ in rt::values(binding.references.begin_mut().__i, binding.references.end_mut().__i) {
                let it = raw_hash_set_2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>::find_mut::<
                    Ptr<Identifier>,
                    map_slot_type<Ptr<Node>, Ptr<Node>>,
                    HashEqHash<Ptr<Node>>,
                >(&*to_clone, ref_.p());
                if ne_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<Node>, Ptr<Node>>>::end_mut::<
                        map_slot_type<Ptr<Node>, Ptr<Node>>,
                    >(&*to_clone)),
                ) {
                    (*it.arrow().second).cast_mut::<Identifier>().m().name = interned;
                }
            }
        };
        let mut renamed: i32 = 0;
        let mut rewired: i32 = 0;
        let mut declared: i32 = 0;
        for binding in rt::values(internal.begin_mut().__i, internal.end_mut().__i) {
            if eq(binding.name, string_view::of(c"arguments")) {
                continue;
            }
            if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(&*used_names, binding.name.p()) != 0
            {
                let fresh = b.fresh_name(binding.name);
                rename(binding, fresh);
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &*used_names,
                    fresh,
                );
                renamed = renamed.wrapping_add(1);
            } else {
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &*used_names,
                    binding.name,
                );
            }
        }
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            prologue = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        for binding in rt::values(external.begin_mut().__i, external.end_mut().__i) {
            if eq(binding.name, string_view::of(c"arguments")) {
                continue;
            }
            let type_ = donor.guess_type_binding(binding);
            rt::scoped!(
                vector<Ptr<Variable>, allocator<Ptr<Variable>>>,
                options = vector::<Ptr<Variable>, allocator<Ptr<Variable>>>::new()
            );
            for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                if eq(v.name, string_view::of(c"arguments")) {
                    continue;
                }
                if binding.assigned && v.is_constant {
                    continue;
                }
                if type_ == js_type::UNKNOWN || v.type_ == type_ {
                    options.push_back_move(v);
                }
            }
            if options.empty() && r.chance(SPLICE_ANY_TYPE_REWIRE_CHANCE.p().call()) {
                for v in rt::each(visible.begin_mut().__i, visible.end_mut().__i) {
                    if eq(v.name, string_view::of(c"arguments")) || (binding.assigned && v.is_constant) {
                        continue;
                    }
                    options.push_back_move(v);
                }
            }
            if !options.empty() {
                let choice = *options.index_mut(r.index(options.size()));
                rename(binding, choice.name);
                rewired = rewired.wrapping_add(1);
            } else {
                // Declare a stand-in before the spliced statement.
                let name: string_view = if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(
                    &*used_names,
                    binding.name.p(),
                ) != 0
                {
                    b.fresh_name(binding.name)
                } else {
                    t.intern(binding.name)
                };
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &*used_names,
                    name,
                );
                if !eq(name, binding.name) {
                    rename(binding, name);
                }
                rt::object!(GenContext, gen_ = context_for_slot(b, slot, ctx));
                let cg = CodeGen::new(gen_);
                prologue.push_back_move(let_(t, name, cg.literal(type_)).cast());
                declared = declared.wrapping_add(1);
            }
        }
        for c in rt::values(clones.begin_mut().__i, clones.end_mut().__i) {
            prologue.push_back_copy(c);
        }
        b.insert_all(slot, prologue.p());
        {
            rt::object!(
                string,
                t_2 = string_printf(
                    c"spliced %s (%zu stmts, %zu nodes; %d renamed, %d rewired, %d declared)".p(),
                    rt::va!(donor_stmt.kind_name(), slice.size(), total_nodes, renamed, rewired, declared)
                )
            );
            ctx.detail.assign_move(t_2);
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
    type_info: ptr::null(),
    slots: SpliceMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

// --- Combine mutator
// -----------------------------------------------------------------------

pub static COMBINE_IIFE_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_chance() {
    COMBINE_IIFE_CHANCE.p().construct(
        string_view::of(c"mutators.Combine.iife_chance"),
        0.5,
        0.0,
        1.0,
        string_view::of(c"probability of merging the partner program as an IIFE rather than flat at the top level"),
    );
}

pub static COMBINE_SLOT_ATTEMPTS: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_slot_attempts() {
    COMBINE_SLOT_ATTEMPTS.p().construct(
        string_view::of(c"mutators.Combine.slot_attempts"),
        8.0,
        1.0,
        16.0,
        string_view::of(c"insertion slots drawn to find one whose strictness suits the partner program"),
    );
}

pub static COMBINE_IIFE_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_iife_at_end_chance() {
    COMBINE_IIFE_AT_END_CHANCE.p().construct(
        string_view::of(c"mutators.Combine.iife_at_end_chance"),
        0.6,
        0.0,
        1.0,
        string_view::of(c"probability that the IIFE goes at the end of the program rather than at a random slot"),
    );
}

pub static COMBINE_FLAT_AT_END_CHANCE: rt::Global<Tunable> = rt::Global::zeroed();

pub unsafe fn start_combine_flat_at_end_chance() {
    COMBINE_FLAT_AT_END_CHANCE.p().construct(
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

rt::derives!(CombineMutator, base: Mutator);

impl CombineMutator {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<CombineMutatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Mutator::destroy(self); }

    /// Fuzzilli: CombineMutator, weight 1, one program per application.
    #[inline]
    pub unsafe fn construct(&self) {
        Mutator::construct(
            self,
            Ptr::to(&mut rt::scoped(string::with_value(c"Combine".p(), rt::zeroed!(allocator<i8>))).0),
            string_view::of(c"merges another whole program in (as an IIFE or flat with renaming)"),
            1.0,
            true,
            1,
        );
        self.m().vptr = Ptr::new(rt::table!(COMBINE_MUTATOR_VTABLE));
    }

    #[inline]
    pub unsafe fn mutate(&self, b: Ptr<Builder>, ctx: Ptr<MutationContext>) -> bool {
        if eq_value_ptrrtcvoid(ctx.partner, Ptr::null()) {
            return false;
        }
        let r = b.rng();
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, donor_tree = ctx.partner.arrow().copy_tree());
        let mut donor_rng = r.fork();
        rt::object!(donor = Builder::construct(donor_tree.get(), donor_rng.p()));
        let donor_root = donor.root();
        if donor_root.body.empty() {
            return false;
        }
        rt::object!(Requirements, req = analyze_requirements(donor_root.cast()));
        let t = b.tree();
        if r.chance(COMBINE_IIFE_CHANCE.p().call()) {
            // IIFE: `(function() { <donor> })();` at a random insertion slot.
            let mut slot = BuilderSlot::new();
            let mut found = false;
            let mut i: i32 = 0;
            while i < COMBINE_SLOT_ATTEMPTS.p().as_int() {
                {
                    slot = if r.chance(COMBINE_IIFE_AT_END_CHANCE.p().call()) {
                        BuilderSlot { list: b.root().body.p(), index: b.root().body.size(), owner: b.root().cast() }
                    } else {
                        b.random_insertion_slot()
                    };
                    if !slot.valid() {
                        return false;
                    }
                    rt::object!(BuilderContext, c = b.context_at_slot(slot.p()));
                    if !req.needs_sloppy || !c.strict {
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
                vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
                body = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
            );
            body.reserve(donor_root.body.size());
            for s in rt::values(donor_root.body.begin_mut().__i, donor_root.body.end_mut().__i) {
                body.push_back_move((*t).clone_node(s));
            }
            let fn_ = function(
                t,
                string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                Ptr::to(&mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0),
                Ptr::to(&mut rt::scoped(vector::new_move(body.p())).0),
                false,
                false,
            )
            .cast::<Expression>();
            b.insert(
                slot.p(),
                expr_stmt(
                    t,
                    call(
                        t,
                        fn_,
                        Ptr::to(&mut rt::scoped(vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()).0),
                    )
                    .cast(),
                )
                .cast(),
            );
            {
                rt::object!(
                    string,
                    t_2 = string_printf(c"combined as IIFE (%zu statements)".p(), rt::va!(donor_root.body.size()))
                );
                ctx.detail.assign_move(t_2);
            }
            return true;
        }
        // Flat merge into the top level, renaming clashing top-level bindings.
        if req.needs_sloppy && b.root().strict {
            return false;
        }
        let donor_scopes = donor.scopes();
        b.reserve_names(donor_scopes.all_names());
        let dest_names = b.scopes().all_names();
        let mut renamed: i32 = 0;
        rt::scoped!(
            vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
            clashing = vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::new()
        );
        let range = donor_scopes.root().bindings.p();
        for binding in rt::values(range.begin_mut().__i, range.end_mut().__i) {
            if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(&*dest_names, binding.name.p()) != 0
            {
                clashing.push_back_copy(binding);
            }
        }
        for binding in rt::values(clashing.begin_mut().__i, clashing.end_mut().__i) {
            rename_binding(donor_tree.get(), binding, b.fresh_name(binding.name));
            renamed = renamed.wrapping_add(1);
        }
        rt::scoped!(
            vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
            statements = vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new()
        );
        for s in rt::values(donor_root.body.begin_mut().__i, donor_root.body.end_mut().__i) {
            if is_directive(s) {
                continue;
            }
            statements.push_back_move((*t).clone_node(s));
        }
        if statements.empty() {
            return false;
        }
        let dest = b.root().body.p();
        let mut first: usize = 0;
        while first < dest.size() && is_directive(*dest.index_mut(first)) {
            first += 1;
        }
        let index: usize = if r.chance(COMBINE_FLAT_AT_END_CHANCE.p().call()) {
            dest.size()
        } else {
            r.range(first as isize, dest.size() as isize) as usize
        };
        let mut slot = BuilderSlot { list: dest, index, owner: b.root().cast() };
        b.insert_all(slot.p(), statements.p());
        {
            rt::object!(
                string,
                t_2 = string_printf(
                    c"combined flat (%zu statements, %d renamed)".p(),
                    rt::va!(statements.size(), renamed)
                )
            );
            ctx.detail.assign_move(t_2);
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
    type_info: ptr::null(),
    slots: CombineMutatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        description: |p0| unsafe { Ptr::new(p0 as *mut Mutator).description() },
        mutate: |p0, p1, p2| unsafe { (*p0).mutate(Ptr::new(p1), Ptr::new(p2)) },
        runtime_assisted: |p0| unsafe { Ptr::new(p0 as *mut Mutator).runtime_assisted() },
        set_insert_counts: |p0, p1, p2| unsafe { Ptr::new(p0 as *mut Mutator).set_insert_counts(p1, p2) },
    },
},));

impl MutatorSet {
    // --- MutatorSet
    // ------------------------------------------------------------------------------

    pub unsafe fn create_default() -> unique_ptr<Self, default_delete<Self>> {
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, set = make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new()));
        let add = {
            let set = set.p();
            move |mut m: unique_ptr<Mutator, default_delete<Mutator>>| {
                let _m = rt::guard(m.p());
                set.candidates.push_back_move(m.get());
                set.mutators.push_back(m.p());
            }
        };
        // Fuzzilli: CodeGenMutator, weight 2, 1-3 insertion points per
        // application, each with about five instructions' worth of new code
        // (defaultCodeGenerationAmount) = 1-3 generator outputs here.
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_2_args_0(
                Ptr::new(rt::literal(b"CodeGen\0")),
                Ptr::new(rt::literal(b"inserts freshly generated statements\0")),
                Ptr::to(&mut 2),
                Ptr::to(&mut rt::scoped(vector::<string, allocator<string>>::new()).0),
                Ptr::to(&mut false),
                /* min_count= */ Ptr::to(&mut 1),
                /* extra_count= */ Ptr::to(&mut 2),
                /* at_top= */ Ptr::to(&mut false),
                /* max_simultaneous= */ Ptr::to(&mut 3),
            ))
            .0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_explore_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_probing_mutator()).0,
        )));
        // Weight 0: never picked at random; the worker applies it to the parent of
        // every mutation chain so that the mutators have fresh values to work with
        // (10-15 values, like Fuzzilli's buildPrefix()). Only generators that
        // cannot throw, in a context that makes CodeGen produce values that cannot
        // throw: an exception in the prefix would fail every mutant of the chain.
        rt::scoped!(vector<string, allocator<string>>, prefix_generators = {
            rt::temp!(t, [string; 12]);
            let a = t.p().cast::<string>();
            *a.m() = string::with_value(c"IntegerDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(1).m() = string::with_value(c"FloatDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(2).m() = string::with_value(c"StringDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(3).m() = string::with_value(c"BooleanDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(4).m() = string::with_value(c"BigIntDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(5).m() = string::with_value(c"RegExpDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(6).m() = string::with_value(c"SymbolDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(7).m() = string::with_value(c"ArrayDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(8).m() = string::with_value(c"ObjectDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(9).m() = string::with_value(c"TypedArrayDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(10).m() = string::with_value(c"ArrowDecl".p(), rt::zeroed!(allocator<i8>));
            *a.add(11).m() = string::with_value(c"TemplateDecl".p(), rt::zeroed!(allocator<i8>));
            vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()))
        });
        let range = cannot_throw_value_generators();
        for name in rt::each(range.begin().__i, range.end().__i) {
            prefix_generators.push_back_copy_3(name);
        }
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_with_2_args_bool(
                Ptr::new(rt::literal(b"Prefix\0")),
                Ptr::new(rt::literal(b"fresh value declarations at the top of a mutation chain's parent\0")),
                Ptr::to(&mut 0),
                prefix_generators.p(),
                Ptr::to(&mut false),
                /* min_count= */ Ptr::to(&mut 10),
                /* extra_count= */ Ptr::to(&mut 5),
                /* at_top= */ Ptr::to(&mut true),
                /* max_simultaneous= */ Ptr::to(&mut 1),
                /* cannot_throw= */ Ptr::to(&mut true),
            ))
            .0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_splice_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_combine_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_input_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_operation_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_expression_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_call_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_remove_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_wrap_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_duplicate_mutator()).0,
        )));
        add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique_reorder_mutator()).0,
        )));
        // No Fuzzilli counterpart as a mutator (Fuzzilli reaches the JIT through
        // its code generators, which CodeGen also has): weight 0 by default.
        {
            rt::temp!(t, [string; 8]);
            rt::temp!(t_2, vector<string, allocator<string>>);
            rt::scoped!(unique_ptr<InsertMutator, default_delete<InsertMutator>>, t_3 = make_unique_with_2_args_string(Ptr::new(rt::literal(b"JitStress\0")), Ptr::new(rt::literal(b"inserts JIT tiering/deopt/GC idioms around existing functions\0")), Ptr::to(&mut 0), {
                let a = t.p().cast::<string>();
                *a.m() = string::with_value(c"JitOptimize".p(), rt::zeroed!(allocator<i8>));
                *a.add(1).m() = string::with_value(c"JitBaseline".p(), rt::zeroed!(allocator<i8>));
                *a.add(2).m() = string::with_value(c"Deopt".p(), rt::zeroed!(allocator<i8>));
                *a.add(3).m() = string::with_value(c"OsrLoop".p(), rt::zeroed!(allocator<i8>));
                *a.add(4).m() = string::with_value(c"NativeCall".p(), rt::zeroed!(allocator<i8>));
                *a.add(5).m() = string::with_value(c"Gc".p(), rt::zeroed!(allocator<i8>));
                *a.add(6).m() = string::with_value(c"ElementsKind".p(), rt::zeroed!(allocator<i8>));
                *a.add(7).m() = string::with_value(c"ShapeChange".p(), rt::zeroed!(allocator<i8>));
                *t_2.p().m() = vector::from_initializer_list_initializer_list(initializer_list::<string>::of(t.live().raw()));
                t_2.live()
            }, Ptr::to(&mut true)));
            add(unique_ptr::<Mutator, default_delete<Mutator>>::from_unique_ptr(t_3.p()));
        }
        rt::scoped!(string, error = string::new());
        if !set.set_selector(
            UniquePtrMutatorSelector::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_string_pair::<8, Mutator>(
                    Ptr::new(rt::literal(b"mutator\0")),
                    Ptr::to(&mut rt::scoped(VectorStringPairF64::new()).0),
                ))
                .0,
            )),
            error.p(),
        ) {
            redline_error!(c"mutators".p(), c"default mutator strategy: %s".p(), error.c_str());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        unique_ptr::new_move(set.p())
    }

    /// Number of fresh values the Prefix mutator declares: min_values plus
    /// 0..extra_values (FuzzConfig::prefix_min_values/prefix_extra_values).
    pub unsafe fn configure_prefix(&self, min_values: i32, extra_values: i32) -> bool {
        let prefix = self.find(string_view::of(c"Prefix"));
        !prefix.is_null() && prefix.dyn_set_insert_counts(min_values, extra_values)
    }

    /// Installs a selection strategy and initializes it with the mutators
    /// (weight names are validated here). Returns false with *error set.
    pub unsafe fn set_selector(&self, mut selector: UniquePtrMutatorSelector, error: Ptr<string>) -> bool {
        let _selector = rt::guard(selector.p());
        if !selector.arrow().dyn_initialize(self.candidates.p(), error) {
            return false;
        }
        self.selector.assign_move::<*mut Mutator, (), ()>(selector.p());
        true
    }

    pub unsafe fn find(&self, name: string_view) -> Ptr<Mutator> {
        for m in rt::each(self.mutators.begin().__i, self.mutators.end().__i) {
            if eq(name, m.name().to_basic_string_view()) {
                return m.get();
            }
        }
        Ptr::null()
    }

    pub unsafe fn names(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new();
        let _names = rt::guard(ret);
        ret.reserve(self.mutators.size());
        for m in rt::each(self.mutators.begin().__i, self.mutators.end().__i) {
            ret.push_back_copy_3(m.name());
        }
        core::mem::forget(_names);
    }

    /// Picks a mutator with the strategy. Mutators needing a partner are only
    /// eligible when `has_partner`.
    pub unsafe fn pick(&self, rng: Ptr<Random>, has_partner: bool) -> Ptr<Mutator> {
        let index = self.selector.arrow().pick::<*mut Mutator>(
            self.candidates.p(),
            rng,
            Ptr::to(
                &mut rt::scoped::<function_2<*const Mutator>>(rt::function!(
                    move |m: Ptr<Mutator>| has_partner || !m.needs_partner()
                ))
                .0,
            ),
        );
        if index == NO_CHOICE { Ptr::null() } else { *self.candidates.index(index) }
    }
}

// --- selection strategies for mutators -------------------------------------
//
// To add one: derive from Selector<Mutator>, then add a Register() line
// below. Parameters are declared in the Entry so that the configuration is
// validated before the fuzzer starts.

pub unsafe fn register_builtin_selectors(registry: Ptr<SelectorRegistry<Mutator>>) {
    {
        rt::temp!(t, SelectorRegistryEntry<Mutator>);
        registry.register({
            let v = t.p();
            v.m().name = string::with_string_view(*WEIGHTED_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
            v.m().doc = string::with_value(
                c"one weighted random draw among the eligible mutators".p(),
                rt::zeroed!(allocator<i8>),
            );
            WeightedSelector::<Mutator>::specs(v.params.p());
            v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrMutatorSelector {
                let params = Ptr::new(params);
                let error = Ptr::new(error);
                rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
                if !read_weight_overrides(params, overrides.p(), error) {
                    return UniquePtrMutatorSelector::from_ptrrtcvoid(Ptr::null());
                }
                // Names are checked against the mutators in
                // Initialize().
                UniquePtrMutatorSelector::from_unique_ptr(Ptr::to(
                    &mut rt::scoped(make_unique_with_args_string_pair::<8, Mutator>(
                        Ptr::new(rt::literal(b"mutator\0")),
                        overrides.p(),
                    ))
                    .0,
                ))
            });
            t.live()
        });
    }
    registry.set_default(*WEIGHTED_SELECTOR_NAME.p());
    rt::temp!(t, SelectorRegistryEntry<Mutator>);
    registry.register({
        let v = t.p();
        v.m().name = string::with_string_view(*ADAPTIVE_SELECTOR_NAME.p(), rt::zeroed!(allocator<i8>));
        v.m().doc = string::with_value(
            c"weighted draw whose weights follow each mutator's recent yield (new corpus programs per execution)".p(),
            rt::zeroed!(allocator<i8>),
        );
        AdaptiveSelector::<Mutator>::specs(v.params.p());
        v.m().factory = Some(|params: *const JsonValue, error: *mut string| -> UniquePtrMutatorSelector {
            let params = Ptr::new(params);
            let error = Ptr::new(error);
            rt::scoped!(VectorStringPairF64, overrides = VectorStringPairF64::new());
            if !read_weight_overrides(params, overrides.p(), error) {
                return UniquePtrMutatorSelector::from_ptrrtcvoid(Ptr::null());
            }
            let mut p = AdaptiveSelector::<Mutator>::read_params(params);
            if !AdaptiveSelector::validate(p.p(), error) {
                return UniquePtrMutatorSelector::from_ptrrtcvoid(Ptr::null());
            }
            UniquePtrMutatorSelector::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_i8::<8, _>(
                    Ptr::new(rt::literal(b"mutator\0")),
                    overrides.p(),
                    p.p(),
                ))
                .0,
            ))
        });
        t.live()
    });
}

impl MutatorSet {
    pub unsafe fn components(&self, ret: Ptr<vector<Ptr<Component>, allocator<Ptr<Component>>>>) {
        *ret.m() = vector::new();
        let _components = rt::guard(ret);
        ret.reserve(self.mutators.size());
        for m in rt::each(self.mutators.begin().__i, self.mutators.end().__i) {
            ret.push_back_move(m.get().cast());
        }
        core::mem::forget(_components);
    }
}

impl MutationContext {
    pub unsafe fn construct(&self) {
        self.m().parent = ProgramPtr::new();
        self.m().partner = ProgramPtr::new();
        self.m().env = Ptr::null();
        self.m().generators = Ptr::null();
        self.m().detail = string::new();
        self.m().probes = vector::<ExploreProbe, allocator<ExploreProbe>>::new();
    }

    pub unsafe fn destroy(&self) {
        self.probes.destroy_2();
        self.detail.destroy();
        self.partner.destroy();
        self.parent.destroy();
    }
}

/// Applies `mutator` to a copy of `parent`'s tree. On success returns the
/// mutated tree; on failure returns nullptr. `rounds` sub-mutations are
/// attempted (at least one must succeed).
/// Applies `mutator` `rounds` times to a copy of `parent`'s tree. Returns the
/// mutated tree, or nullptr if no round changed anything. For runtime-assisted
/// mutators `probes` (if given) receives the inserted probes.
pub unsafe fn apply_mutation(
    mutator: Ptr<Mutator>,
    parent: Ptr<program::Program>,
    partner: Ptr<ProgramPtr>,
    rng: Ptr<Random>,
    env: Ptr<Environment>,
    generators: Ptr<GeneratorSet>,
    mut rounds: i32,
    detail: Ptr<string>,
    probes: Ptr<vector<ExploreProbe, allocator<ExploreProbe>>>,
) -> unique_ptr<Tree, default_delete<Tree>> {
    rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = parent.copy_tree());
    rt::object!(builder = Builder::construct(tree.get(), rng));
    rt::object!(ctx = MutationContext::construct());
    ctx.partner.assign(*partner);
    ctx.m().env = env;
    ctx.m().generators = generators;
    let mut applied: i32 = 0;
    rt::scoped!(string, all = string::new());
    // Runtime-assisted mutators instrument once; their probes are completed
    // by the worker.
    if mutator.dyn_runtime_assisted() {
        rounds = 1;
    }
    for _ in 0..rounds {
        ctx.detail.clear();
        mutator.stats_mut().invocations.post_inc(0);
        if mutator.mutate(builder, ctx) {
            applied = applied.wrapping_add(1);
            if !all.empty() {
                all.add_assign_2(c"; ".p());
            }
            all.add_assign(ctx.detail.p());
        }
    }
    if applied == 0 {
        return unique_ptr::from_ptrrtcvoid(Ptr::null());
    }
    mutator.stats_mut().produced.post_inc(0);
    if !detail.is_null() {
        detail.assign_str_str_2(all.p());
    }
    if !probes.is_null() {
        probes.assign_move_move(ctx.probes.p());
    }
    unique_ptr::new_move(tree.p())
}

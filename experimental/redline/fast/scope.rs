// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/scope.cc, experimental/redline/fast/scope.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::Construct;
use crate::experimental::redline::commands::minimize_command;
use crate::lib::algorithm::remove_if;
use crate::lib::deque::deque;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::memory::{allocator, make_unique_2};
use crate::lib::string::{CharTraitsI8, add_move_move, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::VectorWasmType;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicyStringView;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapFlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    eq_4, ne, ne_const_iterator_2, raw_hash_set, raw_hash_set_const_iterator, raw_hash_set_iterator,
};
use crate::third_party::libc__::src::src::string::to_string;
#[cfg(feature = "redline")]
use crate::experimental::redline::base::log::{redline_warn, string_printf};
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::shell_command;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::selftest_selection::Call_2;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern,
    AwaitExpression, BinaryExpression, BlockStatement, BreakStatement, CallExpression, ChainExpression, ClassData,
    ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement, DoWhileStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression,
    MemberExpression, MethodDefinition, NativeCallExpression, NewExpression, Node, NodeKind, ObjectExpression,
    ObjectPattern, PrivateIdentifier, Property, PropertyDefinition, RestElement, ReturnStatement, SequenceExpression,
    SpreadElement, Statement, StaticBlock, SwitchStatement, TaggedTemplateExpression, TemplateLiteral, ThrowStatement,
    TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration, VariableDeclarator, VariableKind,
    WhileStatement, WithStatement, YieldExpression, for_each_child, node_kind_name, walk,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::functional::function_71;
#[cfg(feature = "redline")]
use crate::lib::memory::UniquePtrScopeAnalysis;
#[cfg(feature = "redline")]
use crate::lib::utility::PairStringViewBasicStringViewConstBinding;
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorAnnexBFunction, VectorBinding, VectorExpressionPtrAllocator, VectorIdentifier, VectorNodePtrAllocator,
    VectorPendingReference, VectorScopePtrAllocator, VectorStatementPtrAllocator, VectorSwitchCase,
    VectorTemplateElement, VectorVariableDeclarator,
};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapBinding, FlatHashMapPolicyBinding, FlatHashMapStringView,
};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeBinding;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::RawHashMapStringView;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorScope, RawHashSetStringView,
};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringHash};

// Scope analysis: which identifiers are declarations, which are references,
// and which declaration every reference resolves to. This is the substrate
// for every mutation that moves, deletes or introduces code: "what is
// visible here?", "is this name free?", "who uses this variable?".
//
// The analysis is deliberately a static approximation of the spec:
// - `var` and function declarations hoist to the nearest function/script
//   scope, lexical declarations (`let`, `const`, `class`, `using`) bind in
//   the nearest block scope.
// - A function with non-simple parameters gets a separate var scope for
//   its body (as in the spec and in V8's parser); a body `var` that
//   redeclares a parameter is treated as the same binding.
// - A class declaration has one binding (the outer, mutable one); the
//   immutable inner name binding is only modelled for class expressions.
// - Sloppy-mode Annex B function hoisting out of blocks and `var`
//   redeclarations of catch parameters are not modelled; the bindings
//   involved are flagged (Binding::pinned) instead.
// - Direct `eval` and `with` make scopes dynamic; such scopes are flagged
//   and references inside them resolve as usual but must be treated with
//   suspicion by callers (see Scope::is_dynamic()).
// - References that resolve to nothing are globals (builtins, properties
//   of the global object or runtime errors).
// Results are valid until the tree is modified.

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeKind {
    /// the whole program
    Script,
    /// function/method/getter/setter/constructor (params + body)
    Function,
    /// arrow function (no own this/arguments)
    Arrow,
    /// body of a function with non-simple parameters: its
    /// `var`s live in a scope of their own that parameter
    /// default expressions cannot see
    FunctionBody,
    /// { } block, switch body, for-head lexical scope
    Block,
    /// catch (param) binding scope
    Catch,
    /// class name binding visible inside the class body
    Class,
    /// class static { } block (a var scope)
    StaticBlock,
    /// class field initializer (a function-like scope)
    FieldInit,
    /// with (o) { } body: dynamic
    With,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BindingKind {
    Var,
    Let,
    Const,
    Using,
    AwaitUsing,
    /// function declaration
    Function,
    /// class declaration
    Class,
    /// formal parameter (including rest and pattern parts)
    Parameter,
    CatchParameter,
    /// the name of a named function expression (inner binding)
    FunctionName,
    /// the inner binding of a (named) class
    ClassName,
    /// `arguments` in non-arrow functions
    Implicit,
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub kind: BindingKind,
    pub scope: *mut Scope,
    /// The Identifier node that declares the binding (nullptr for Implicit).
    pub identifier: *mut Identifier,
    /// The declaring statement/parameter/function node (nullptr for Implicit).
    pub declaration: *mut Node,
    /// Every declaring identifier (`var x; var x;` has two), first one is
    /// `identifier`.
    pub declarations: VectorIdentifier,
    /// All reference sites, in source order (reads, writes, updates).
    pub references: VectorIdentifier,
    /// True if some reference assigns to the binding.
    pub assigned: bool,
    /// True if some reference sits in a dynamic scope (`with` body, scope
    /// with direct eval), where it may not actually refer to this binding.
    pub has_dynamic_reference: bool,
    /// True if the binding takes part in a sloppy-mode Annex B interaction the
    /// analysis does not model precisely: a `var` redeclaring a catch
    /// parameter inside its catch block (the initializer assigns the
    /// parameter), or a block-level function declaration that is hoisted to
    /// the function scope unless a lexical binding of the same name is in the
    /// way. Renaming such bindings may change the program.
    pub pinned: bool,
    /// True if the binding's name is observable as the `name` of a function
    /// or class: `let f = function() {}`, `const C = class {}`,
    /// `x = () => {}`, `{f = function() {}} = o`.
    pub names_function: bool,
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "redline")]
impl Binding {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            kind: BindingKind::Var,
            scope: std::ptr::null_mut::<Scope>(),
            identifier: std::ptr::null_mut::<Identifier>(),
            declaration: std::ptr::null_mut::<Node>(),
            declarations: VectorIdentifier::new(),
            references: VectorIdentifier::new(),
            assigned: false,
            has_dynamic_reference: false,
            pinned: false,
            names_function: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorIdentifier::destroy(&raw mut (*this).references);
        VectorIdentifier::destroy(&raw mut (*this).declarations);
    }
}

#[cfg(feature = "redline")]
impl New for Binding {
    #[inline(always)]
    unsafe fn new() -> Self { Binding::new() }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for Binding {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Binding::destroy(this) }
}

#[cfg(feature = "redline")]
impl Binding {
    #[inline]
    pub unsafe fn is_lexical(this: *const Self) -> bool {
        matches!(
            (*this).kind,
            BindingKind::Let | BindingKind::Const | BindingKind::Using | BindingKind::AwaitUsing | BindingKind::Class
        )
    }

    #[inline]
    pub unsafe fn is_constant(this: *const Self) -> bool {
        matches!(
            (*this).kind,
            BindingKind::Const
                | BindingKind::Using
                | BindingKind::AwaitUsing
                | BindingKind::FunctionName
                | BindingKind::ClassName
        )
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub kind: ScopeKind,
    pub parent: *mut Scope,
    /// The node that introduced the scope (Program, function, block, ...).
    pub node: *mut Node,
    pub children: VectorScopePtrAllocator,
    /// Bindings in declaration order.
    pub bindings: VectorBinding,
    /// Name lookup; for duplicate `var`s the first declaration wins. A flat
    /// table: one allocation per scope with bindings instead of one per name.
    pub by_name: FlatHashMapBinding,
    pub strict: bool,
    pub is_async: bool,
    pub is_generator: bool,
    /// A direct `eval(...)` call occurs in this scope (not in nested
    /// functions): any name may be introduced or read dynamically.
    pub has_direct_eval: bool,
    /// This scope or a nested one has direct eval or is a `with` scope, so
    /// bindings declared here may be accessed by name from such code.
    pub dynamic_inside: bool,
    /// Source range of the scope's node.
    pub start: i32,
    pub end: i32,
}

#[cfg(feature = "redline")]
impl Scope {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: ScopeKind::Block,
            parent: std::ptr::null_mut::<Self>(),
            node: std::ptr::null_mut::<Node>(),
            children: VectorScopePtrAllocator::new(),
            bindings: VectorBinding::new(),
            by_name: FlatHashMapBinding::new(),
            strict: false,
            is_async: false,
            is_generator: false,
            has_direct_eval: false,
            dynamic_inside: false,
            start: -1,
            end: -1,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlatHashMapBinding::destroy::<24>(&raw mut (*this).by_name);
        VectorBinding::destroy(&raw mut (*this).bindings);
        VectorScopePtrAllocator::destroy(&raw mut (*this).children);
    }
}

#[cfg(feature = "redline")]
impl New for Scope {
    #[inline(always)]
    unsafe fn new() -> Self { Scope::new() }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Scope::destroy(this) }
}

#[cfg(feature = "redline")]
impl Scope {
    /// True for scopes that can declare `var`s: script, function (or its
    /// separate body scope), static block, field initializer.
    #[inline]
    pub unsafe fn is_var_scope(this: *const Self) -> bool {
        matches!(
            (*this).kind,
            ScopeKind::Script
                | ScopeKind::Function
                | ScopeKind::Arrow
                | ScopeKind::FunctionBody
                | ScopeKind::StaticBlock
                | ScopeKind::FieldInit
        )
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis {
    pub root: *mut Scope,
    /// Object storage: a deque keeps addresses stable without one heap
    /// allocation per object. scopes_/bindings_ list the same objects in
    /// creation order.
    pub scope_storage: deque<Scope>,
    pub binding_storage: deque<Binding>,
    pub scopes: VectorScopePtrAllocator,
    pub bindings: VectorBinding,
    /// by Node::id
    pub scope_of: VectorScopePtrAllocator,
    /// by Node::id
    pub binding_of: VectorBinding,
    /// by Node::id, IdFlag bits
    pub id_flags: VectorWasmType,
    pub unresolved: VectorIdentifier,
    pub all_names: FlatHashSetStringView,
}

/// Per-node facts are kept in vectors indexed by Node::id: ids are dense
/// (0 .. Tree::id_limit() at analysis time), so this replaces a hash lookup
/// and a heap node per entry by an array access. Nodes created after the
/// analysis have ids beyond the vectors and are simply unknown.
pub type IdFlag = u8;
pub mod id_flag {
    pub const IS_REFERENCE: u8 = 1;
    pub const IS_DECLARATION: u8 = 2;
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Scope { (*this).root }

    /// All scopes / bindings in creation order (pre-order of the tree).
    #[inline]
    pub unsafe fn scopes(this: *const Self) -> *const VectorScopePtrAllocator { &raw const (*this).scopes }

    #[inline]
    pub unsafe fn bindings(this: *const Self) -> *const VectorBinding { &raw const (*this).bindings }

    /// Reference identifiers that resolve to no binding (globals/builtins).
    #[inline]
    pub unsafe fn unresolved(this: *const Self) -> *const VectorIdentifier { &raw const (*this).unresolved }

    /// Every identifier name in the program (declarations, references,
    /// property names, labels).
    #[inline]
    pub unsafe fn all_names(this: *const Self) -> *const FlatHashSetStringView { &raw const (*this).all_names }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RenameScope {
    /// everything whose name is not observable through
    /// Function.prototype.name: no function/class names, no
    /// variables initialized with anonymous functions/classes
    Variables,
    All,
}

pub unsafe fn scope_kind_name(kind: ScopeKind) -> *const i8 {
    match kind {
        ScopeKind::Script => c"script".as_ptr(),
        ScopeKind::Function => c"function".as_ptr(),
        ScopeKind::Arrow => c"arrow".as_ptr(),
        ScopeKind::FunctionBody => c"function-body".as_ptr(),
        ScopeKind::Block => c"block".as_ptr(),
        ScopeKind::Catch => c"catch".as_ptr(),
        ScopeKind::Class => c"class".as_ptr(),
        ScopeKind::StaticBlock => c"static-block".as_ptr(),
        ScopeKind::FieldInit => c"field-init".as_ptr(),
        ScopeKind::With => c"with".as_ptr(),
    }
}

pub unsafe fn binding_kind_name(kind: BindingKind) -> *const i8 {
    match kind {
        BindingKind::Var => c"var".as_ptr(),
        BindingKind::Let => c"let".as_ptr(),
        BindingKind::Const => c"const".as_ptr(),
        BindingKind::Using => c"using".as_ptr(),
        BindingKind::AwaitUsing => c"await-using".as_ptr(),
        BindingKind::Function => c"function".as_ptr(),
        BindingKind::Class => c"class".as_ptr(),
        BindingKind::Parameter => c"param".as_ptr(),
        BindingKind::CatchParameter => c"catch-param".as_ptr(),
        BindingKind::FunctionName => c"function-name".as_ptr(),
        BindingKind::ClassName => c"class-name".as_ptr(),
        BindingKind::Implicit => c"implicit".as_ptr(),
    }
}

#[cfg(feature = "redline")]
impl Binding {
    /// True if renaming the binding and all its references cannot change the
    /// program's meaning: no dynamic scoping involved, not `arguments`, not a
    /// script-level binding (those are reachable by name from other scripts,
    /// `new Function` bodies and indirect eval), no Annex B interaction.
    pub unsafe fn safe_to_rename(this: *const Self) -> bool {
        if matches!((*this).kind, BindingKind::Implicit) {
            return false;
        }
        if (*this).pinned || (*this).has_dynamic_reference {
            return false;
        }
        if (*this).scope.is_null() {
            return false;
        }
        if Scope::is_dynamic((*this).scope) || (*(*this).scope).dynamic_inside {
            return false;
        }
        // Declaring `arguments` changes whether and where the arguments object
        // exists; leave the name alone in either direction.
        if eq(
            (*this).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"arguments".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) {
            return false;
        }
        // Script-level bindings are reachable by name from outside the program
        // text: other scripts, `new Function` bodies, indirect eval, and for
        // `var`/function declarations also as properties of the global object.
        if matches!((*(*this).scope).kind, ScopeKind::Script) {
            return false;
        }
        true
    }
}

#[cfg(feature = "redline")]
impl Scope {
    /// True if names in this scope or an enclosing one may be resolved
    /// dynamically (`with`, direct eval).
    pub unsafe fn is_dynamic(this: *const Self) -> bool {
        let mut s = this;
        while !s.is_null() {
            if matches!((*s).kind, ScopeKind::With) || (*s).has_direct_eval {
                return true;
            }
            s = (*s).parent;
        }
        false
    }

    /// The nearest enclosing function-like scope (or the script scope).
    pub unsafe fn var_scope(this: *mut Self) -> *mut Self {
        let mut s = this;
        while !Self::is_var_scope(s) && !(*s).parent.is_null() {
            s = (*s).parent;
        }
        s
    }

    pub unsafe fn var_scope_const(this: *const Self) -> *const Self { Self::var_scope(this as *mut Self) }

    /// The nearest enclosing non-arrow function scope, or nullptr at the
    /// script level: where `this`/`arguments`/`new.target` come from.
    pub unsafe fn this_scope(this: *const Self) -> *const Self {
        let mut s = this;
        while !s.is_null() {
            if matches!((*s).kind, ScopeKind::Function | ScopeKind::StaticBlock | ScopeKind::FieldInit) {
                return s;
            }
            s = (*s).parent;
        }
        std::ptr::null::<Self>()
    }

    pub unsafe fn lookup(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut Binding {
        let mut s = this;
        while !s.is_null() {
            let it = raw_hash_set::<FlatHashMapPolicyBinding>::find_const::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw const (*s).by_name.base.base, &raw const name);
            if ne_const_iterator_2::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                &raw const it,
                &raw_hash_set::<FlatHashMapPolicyBinding>::end_const::<MapSlotTypeBinding>(
                    &raw const (*s).by_name.base.base,
                ),
            ) {
                return (*raw_hash_set_const_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(
                    &raw const it,
                ))
                .second;
            }
            s = (*s).parent;
        }
        std::ptr::null_mut::<Binding>()
    }

    pub unsafe fn depth(this: *const Self) -> i32 {
        let mut depth: i32 = 0;
        let mut s = (*this).parent as *const Self;
        while !s.is_null() {
            depth = depth.wrapping_add(1);
            s = (*s).parent;
        }
        depth
    }
}

/// Collects the binding identifiers of a pattern (Identifier, ObjectPattern,
/// ArrayPattern, AssignmentPattern, RestElement) in source order. Default
/// value expressions and computed keys are not descended into.
#[cfg(feature = "redline")]
pub unsafe fn collect_bound_identifiers(pattern: *mut Node, out: *mut VectorIdentifier) {
    if pattern.is_null() {
        return;
    }
    match (*pattern).kind {
        NodeKind::Identifier => {
            VectorIdentifier::push_back_move_move(out, Node::cast::<Identifier>(pattern));
        }
        NodeKind::ObjectPattern => {
            let range = &raw mut (*Node::cast::<ObjectPattern>(pattern)).properties;
            for property in rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i)
            {
                let p = Node::as_::<Property, { Property::KIND as u8 }>(property);
                if !p.is_null() {
                    collect_bound_identifiers((*p).value as *mut Node, out);
                } else {
                    collect_bound_identifiers(property, out);
                }
            }
        }
        NodeKind::ArrayPattern => {
            let range = &raw mut (*Node::cast::<ArrayPattern>(pattern)).elements;
            for element in
                rt::values(VectorExpressionPtrAllocator::begin(range).__i, VectorExpressionPtrAllocator::end(range).__i)
            {
                collect_bound_identifiers(element as *mut Node, out);
            }
        }
        NodeKind::AssignmentPattern => {
            collect_bound_identifiers((*Node::cast::<AssignmentPattern>(pattern)).left as *mut Node, out);
        }
        NodeKind::RestElement => {
            collect_bound_identifiers((*Node::cast::<RestElement>(pattern)).argument as *mut Node, out);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder {
    pub analysis: *mut ScopeAnalysis,
    pub current: *mut Scope,
    pub pending: VectorPendingReference,
    pub annex_b_functions: VectorAnnexBFunction,
    pub names_function_ids: VectorIdentifier,
    /// Names of the function declarations directly in a FunctionBody scope.
    pub body_function_names: FlatHashMapStringView,
}

#[cfg(feature = "redline")]
impl ScopeBuilder {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        FlatHashMapStringView::destroy_3(&raw mut (*this).body_function_names);
        VectorIdentifier::destroy(&raw mut (*this).names_function_ids);
        VectorAnnexBFunction::destroy(&raw mut (*this).annex_b_functions);
        VectorPendingReference::destroy(&raw mut (*this).pending);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingReference {
    pub identifier: *mut Identifier,
    pub scope: *mut Scope,
    pub is_write: bool,
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeGuard {
    pub builder: *mut ScopeBuilder,
    pub saved: *mut Scope,
}

#[cfg(feature = "redline")]
impl ScopeGuard {
    #[inline]
    pub unsafe fn new(builder: *mut ScopeBuilder, scope: *mut Scope) -> Self {
        let this = Self { builder, saved: (*builder).current };
        (*this.builder).current = scope;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).builder).current = (*this).saved; }
}

#[cfg(feature = "redline")]
impl rt::Destroy for ScopeGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeGuard) { ScopeGuard::destroy(this) }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnexBFunction {
    pub var_scope: *mut Scope,
    pub name: basic_string_view<i8, CharTraitsI8>,
}

#[cfg(feature = "redline")]
impl ScopeBuilder {
    #[inline]
    pub unsafe fn new(analysis: *mut ScopeAnalysis) -> Self {
        Self {
            analysis,
            current: std::ptr::null_mut::<Scope>(),
            pending: VectorPendingReference::new(),
            annex_b_functions: VectorAnnexBFunction::new(),
            names_function_ids: VectorIdentifier::new(),
            body_function_names: FlatHashMapStringView::new(),
        }
    }

    #[inline]
    pub unsafe fn build(this: *mut Self, tree: *mut Tree) {
        let program = Tree::root(tree);
        let root = Self::new_scope(this, ScopeKind::Script, program as *mut Node);
        (*root).strict = (*program).strict;
        (*(*this).analysis).root = root;
        (*this).current = root;
        for statement in rt::values(
            VectorStatementPtrAllocator::begin(&raw mut (*program).body).__i,
            VectorStatementPtrAllocator::end(&raw mut (*program).body).__i,
        ) {
            Self::visit_statement(this, statement);
        }
        Self::resolve(this);
        Self::pin_annex_b_functions(this);
        for identifier in rt::values(
            VectorIdentifier::begin(&raw mut (*this).names_function_ids).__i,
            VectorIdentifier::end(&raw mut (*this).names_function_ids).__i,
        ) {
            let binding = ScopeAnalysis::binding_of((*this).analysis, identifier);
            if !binding.is_null() {
                (*binding).names_function = true;
            }
        }
        Self::fill_missing_scopes(this, program as *mut Node);
        Self::propagate_dynamic(root);
    }

    // --- scopes and bindings ---

    #[inline]
    pub unsafe fn new_scope(this: *mut Self, kind: ScopeKind, node: *mut Node) -> *mut Scope {
        let scope = ScopeAnalysis::new_scope((*this).analysis);
        (*scope).kind = kind;
        (*scope).node = node;
        (*scope).parent = (*this).current;
        (*scope).start = (*node).start;
        (*scope).end = (*node).end;
        if !(*this).current.is_null() {
            (*scope).strict = (*(*this).current).strict;
            (*scope).is_async = (*(*this).current).is_async;
            (*scope).is_generator = (*(*this).current).is_generator;
            VectorScopePtrAllocator::push_back(&raw mut (*(*this).current).children, scope);
        }
        if !node.is_null() {
            ScopeAnalysis::set_scope_of((*this).analysis, node, scope);
        }
        scope
    }

    #[inline]
    pub unsafe fn enter(this: *mut Self, node: *mut Node) {
        if !node.is_null() {
            ScopeAnalysis::set_scope_if_unset((*this).analysis, node, (*this).current);
        }
    }

    #[inline]
    pub unsafe fn note_name(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) {
        raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(&raw mut (*(*this).analysis).all_names.base, name);
    }

    #[inline]
    pub unsafe fn declare(
        this: *mut Self,
        identifier: *mut Identifier,
        kind: BindingKind,
        declaration: *mut Node,
        scope: *mut Scope,
    ) -> *mut Binding {
        Self::note_name(this, (*identifier).name);
        ScopeAnalysis::add_flag((*this).analysis, identifier, id_flag::IS_DECLARATION);
        if matches!(kind, BindingKind::Var) {
            let merged = Self::var_merge_target(this, (*identifier).name, scope);
            if !merged.is_null() {
                VectorIdentifier::push_back(&raw mut (*merged).declarations, identifier);
                ScopeAnalysis::set_binding_of((*this).analysis, identifier, merged);
                Self::pin_catch_parameter_redeclaration(this, merged);
                return merged;
            }
        }
        let mut result: *mut Binding = std::ptr::null_mut::<Binding>();
        let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
            basic_string_view<i8, CharTraitsI8>,
            MapSlotTypeBinding,
            PairStringViewBasicStringViewConstBinding,
            FlatHashMapPolicyBase,
            StringHash,
        >(&raw mut (*scope).by_name.base.base, &raw const (*identifier).name);
        if ne::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
            &raw const it,
            &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(&raw mut (*scope).by_name.base.base),
        ) {
            let existing =
                (*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it)).second;
            let existing_is_inner_name = matches!((*existing).kind, BindingKind::FunctionName | BindingKind::ClassName);
            if !existing_is_inner_name {
                // Redeclaration (`var x; var x;`, or an early error we tolerate):
                // one binding, several declaration sites. `var x; function x(){}`
                // is a function binding (its name is observable).
                VectorIdentifier::push_back(&raw mut (*existing).declarations, identifier);
                if matches!(kind, BindingKind::Function) && matches!((*existing).kind, BindingKind::Var) {
                    (*existing).kind = BindingKind::Function;
                }
                ScopeAnalysis::set_binding_of((*this).analysis, identifier, existing);
                result = existing;
            }
            // Parameters and body declarations shadow a function expression's
            // own name; keep the inner-name binding around but hide it.
        }
        if result.is_null() {
            let binding = ScopeAnalysis::new_binding((*this).analysis);
            (*binding).name = (*identifier).name;
            (*binding).kind = kind;
            (*binding).scope = scope;
            (*binding).identifier = identifier;
            (*binding).declaration = declaration;
            VectorIdentifier::push_back(&raw mut (*binding).declarations, identifier);
            result = binding;
            VectorBinding::push_back(&raw mut (*scope).bindings, result);
            *RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyBinding>::index_key_2::<
                basic_string_view<i8, CharTraitsI8>,
            >(&raw mut (*scope).by_name.base, &raw const (*result).name) = result;
            ScopeAnalysis::set_binding_of((*this).analysis, identifier, result);
        }
        if matches!(kind, BindingKind::Var) {
            Self::pin_catch_parameter_redeclaration(this, result);
        }
        result
    }

    /// A `var` does not always create a binding of its own:
    /// - in the separate body scope of a function with non-simple parameters,
    ///   `var x` where `x` is a parameter creates a body binding that is
    ///   initialized from the parameter; treating both as one binding keeps
    ///   renaming sound (closures in parameter defaults do not observe body
    ///   writes, which a later dataflow analysis may want to model);
    /// - `var arguments` in a function keeps the implicit arguments object.
    #[inline]
    pub unsafe fn var_merge_target(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        var_scope: *mut Scope,
    ) -> *mut Binding {
        let mut function_scope = var_scope;
        if matches!((*var_scope).kind, ScopeKind::FunctionBody) {
            function_scope = (*var_scope).parent;
            let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if ne::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                &raw const it,
                &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(
                    &raw mut (*function_scope).by_name.base.base,
                ),
            ) && matches!(
                (*(*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                    .second)
                    .kind,
                BindingKind::Parameter
            ) {
                // Unless a function declaration in the body owns the name: then
                // the body binding starts out as that function, not the parameter.
                let names = RawHashSetStringView::find::<
                    *mut Scope,
                    map_slot_type<*mut Scope, FlatHashSetStringView>,
                    (),
                    (),
                    HashEqHash<*mut Scope>,
                >(&raw mut (*this).body_function_names.base.base, &raw const var_scope);
                if eq_4::<
                    FlatHashMapPolicy<*mut Scope, FlatHashSetStringView>,
                    map_slot_type<*mut Scope, FlatHashSetStringView>,
                >(
                    &raw const names,
                    &RawHashSetStringView::end::<map_slot_type<*mut Scope, FlatHashSetStringView>>(
                        &raw mut (*this).body_function_names.base.base,
                    ),
                ) || raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                    basic_string_view<i8, CharTraitsI8>,
                    basic_string_view<i8, CharTraitsI8>,
                    FlatHashSetPolicyStringView,
                    StringHash,
                >(
                    &raw mut (*RawHashSetIteratorScope::arrow(&raw const names)).second
                        as *const raw_hash_set<FlatHashSetPolicyStringView>,
                    &raw const name,
                ) == 0
                {
                    return (*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(
                        &raw const it,
                    ))
                    .second;
                }
            }
        }
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"arguments".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
        ) && matches!((*function_scope).kind, ScopeKind::Function)
        {
            let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
                basic_string_view<i8, CharTraitsI8>,
                MapSlotTypeBinding,
                PairStringViewBasicStringViewConstBinding,
                FlatHashMapPolicyBase,
                StringHash,
            >(&raw mut (*function_scope).by_name.base.base, &raw const name);
            if eq_4::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                &raw const it,
                &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(
                    &raw mut (*function_scope).by_name.base.base,
                ),
            ) {
                return Self::implicit_arguments(this, function_scope);
            }
            if matches!(
                (*(*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                    .second)
                    .kind,
                BindingKind::Implicit
            ) {
                return (*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                    .second;
            }
        }
        std::ptr::null_mut::<Binding>()
    }

    /// Annex B.3.4: `var e` inside `catch (e)` is allowed in sloppy and strict
    /// code alike; the declaration hoists as usual but its initializer assigns
    /// the catch parameter. Neither binding can be renamed on its own.
    #[inline]
    pub unsafe fn pin_catch_parameter_redeclaration(this: *mut Self, var_binding: *mut Binding) {
        let mut s = (*this).current;
        while !s.is_null() && s != (*var_binding).scope {
            'next: {
                if !matches!((*s).kind, ScopeKind::Catch) {
                    break 'next;
                }
                let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
                    basic_string_view<i8, CharTraitsI8>,
                    MapSlotTypeBinding,
                    PairStringViewBasicStringViewConstBinding,
                    FlatHashMapPolicyBase,
                    StringHash,
                >(&raw mut (*s).by_name.base.base, &raw const (*var_binding).name);
                if ne::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                    &raw const it,
                    &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(
                        &raw mut (*s).by_name.base.base,
                    ),
                ) && matches!(
                    (*(*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                        .second)
                        .kind,
                    BindingKind::CatchParameter
                ) {
                    (*(*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                        .second)
                        .pinned = true;
                    (*var_binding).pinned = true;
                }
            }
            s = (*s).parent;
        }
    }

    #[inline]
    pub unsafe fn reference(this: *mut Self, identifier: *mut Identifier, is_write: bool) {
        Self::note_name(this, (*identifier).name);
        Self::enter(this, &raw mut (*identifier).base.base);
        ScopeAnalysis::add_flag((*this).analysis, identifier, id_flag::IS_REFERENCE);
        VectorPendingReference::push_back_move_move_2(
            &raw mut (*this).pending,
            &mut PendingReference { identifier, scope: (*this).current, is_write },
        );
    }

    // --- statements ---

    #[inline]
    pub unsafe fn visit_statements(this: *mut Self, statements: *const VectorStatementPtrAllocator) {
        for statement in rt::values(
            VectorStatementPtrAllocator::begin_const(statements).__i,
            VectorStatementPtrAllocator::end_const(statements).__i,
        ) {
            Self::visit_statement(this, statement);
        }
    }

    #[inline]
    pub unsafe fn visit_block_body(this: *mut Self, block: *mut BlockStatement) {
        // The statements of a block whose scope was already created.
        Self::enter(this, &raw mut (*block).base.base);
        Self::visit_statements(this, &raw const (*block).body);
    }

    #[inline]
    pub unsafe fn visit_block(this: *mut Self, block: *mut BlockStatement) {
        let scope = Self::new_scope(this, ScopeKind::Block, &raw mut (*block).base.base);
        let _guard = rt::scoped(ScopeGuard::new(this, scope));
        Self::visit_statements(this, &raw const (*block).body);
    }

    #[inline]
    pub unsafe fn visit_statement(this: *mut Self, statement: *mut Statement) {
        if statement.is_null() {
            return;
        }
        Self::enter(this, statement as *mut Node);
        match (*statement).base.kind {
            NodeKind::ExpressionStatement => {
                Self::visit_expression(this, (*Node::cast::<ExpressionStatement>(statement as *mut Node)).expression);
            }
            NodeKind::BlockStatement => {
                Self::visit_block(this, Node::cast::<BlockStatement>(statement as *mut Node));
            }
            NodeKind::EmptyStatement | NodeKind::DebuggerStatement => {}
            NodeKind::WithStatement => {
                let s = Node::cast::<WithStatement>(statement as *mut Node);
                Self::visit_expression(this, (*s).object);
                let scope = Self::new_scope(this, ScopeKind::With, &raw mut (*s).base.base);
                let _guard = rt::scoped(ScopeGuard::new(this, scope));
                Self::visit_statement(this, (*s).body);
            }
            NodeKind::ReturnStatement => {
                Self::visit_expression(this, (*Node::cast::<ReturnStatement>(statement as *mut Node)).argument);
            }
            NodeKind::ThrowStatement => {
                Self::visit_expression(this, (*Node::cast::<ThrowStatement>(statement as *mut Node)).argument);
            }
            NodeKind::LabeledStatement => {
                let s = Node::cast::<LabeledStatement>(statement as *mut Node);
                Self::note_name(this, (*(*s).label).name);
                Self::enter(this, &raw mut (*(*s).label).base.base);
                Self::visit_statement(this, (*s).body);
            }
            NodeKind::BreakStatement => {
                let s = Node::cast::<BreakStatement>(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::note_name(this, (*(*s).label).name);
                    Self::enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            NodeKind::ContinueStatement => {
                let s = Node::cast::<ContinueStatement>(statement as *mut Node);
                if !(*s).label.is_null() {
                    Self::note_name(this, (*(*s).label).name);
                    Self::enter(this, &raw mut (*(*s).label).base.base);
                }
            }
            NodeKind::IfStatement => {
                let s = Node::cast::<IfStatement>(statement as *mut Node);
                Self::visit_expression(this, (*s).test);
                Self::visit_statement(this, (*s).consequent);
                Self::visit_statement(this, (*s).alternate);
            }
            NodeKind::SwitchStatement => {
                let s = Node::cast::<SwitchStatement>(statement as *mut Node);
                Self::visit_expression(this, (*s).discriminant);
                let scope = Self::new_scope(this, ScopeKind::Block, &raw mut (*s).base.base);
                let _guard = rt::scoped(ScopeGuard::new(this, scope));
                for switch_case in rt::values(
                    VectorSwitchCase::begin(&raw mut (*s).cases).__i,
                    VectorSwitchCase::end(&raw mut (*s).cases).__i,
                ) {
                    Self::enter(this, switch_case as *mut Node);
                    Self::visit_expression(this, (*switch_case).test);
                    Self::visit_statements(this, &raw const (*switch_case).consequent);
                }
            }
            NodeKind::TryStatement => {
                let s = Node::cast::<TryStatement>(statement as *mut Node);
                Self::visit_block(this, (*s).block);
                if !(*s).handler.is_null() {
                    let scope = Self::new_scope(this, ScopeKind::Catch, (*s).handler as *mut Node);
                    let _guard = rt::scoped(ScopeGuard::new(this, scope));
                    if !(*(*s).handler).param.is_null() {
                        Self::visit_binding_pattern(
                            this,
                            (*(*s).handler).param as *mut Node,
                            BindingKind::CatchParameter,
                            (*s).handler as *mut Node,
                        );
                    }
                    Self::visit_block(this, (*(*s).handler).body);
                }
                if !(*s).finalizer.is_null() {
                    Self::visit_block(this, (*s).finalizer);
                }
            }
            NodeKind::WhileStatement => {
                let s = Node::cast::<WhileStatement>(statement as *mut Node);
                Self::visit_expression(this, (*s).test);
                Self::visit_statement(this, (*s).body);
            }
            NodeKind::DoWhileStatement => {
                let s = Node::cast::<DoWhileStatement>(statement as *mut Node);
                Self::visit_statement(this, (*s).body);
                Self::visit_expression(this, (*s).test);
            }
            NodeKind::ForStatement => {
                let s = Node::cast::<ForStatement>(statement as *mut Node);
                let scope: *mut Scope = if Self::has_lexical_declaration((*s).init) {
                    Self::new_scope(this, ScopeKind::Block, &raw mut (*s).base.base)
                } else {
                    (*this).current
                };
                let _guard = rt::scoped(ScopeGuard::new(this, scope));
                if !(*s).init.is_null() {
                    let declaration = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>((*s).init);
                    if !declaration.is_null() {
                        Self::visit_variable_declaration(this, declaration);
                    } else {
                        Self::visit_expression(this, Node::cast::<Expression>((*s).init));
                    }
                }
                Self::visit_expression(this, (*s).test);
                Self::visit_expression(this, (*s).update);
                Self::visit_statement(this, (*s).body);
            }
            NodeKind::ForInStatement => {
                let s = Node::cast::<ForInStatement>(statement as *mut Node);
                Self::visit_for_each(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            NodeKind::ForOfStatement => {
                let s = Node::cast::<ForOfStatement>(statement as *mut Node);
                Self::visit_for_each(this, s as *mut Statement, (*s).left, (*s).right, (*s).body);
            }
            NodeKind::FunctionDeclaration => {
                let fn_ = Node::cast::<FunctionDeclaration>(statement as *mut Node);
                if !(*fn_).base_function_data.name.is_null() {
                    let binding = Self::declare(
                        this,
                        (*fn_).base_function_data.name,
                        BindingKind::Function,
                        fn_ as *mut Node,
                        (*this).current,
                    );
                    Self::enter(this, &raw mut (*(*fn_).base_function_data.name).base.base);
                    // Annex B.3.3: in sloppy code a plain function declared in a block
                    // is also hoisted as a `var` to the enclosing function scope,
                    // unless a lexical declaration of the same name is in the way.
                    if !(*(*this).current).strict
                        && !Scope::is_var_scope((*this).current)
                        && !(*fn_).base_function_data.is_async
                        && !(*fn_).base_function_data.is_generator
                    {
                        (*binding).pinned = true;
                        VectorAnnexBFunction::push_back_move_move_2(
                            &raw mut (*this).annex_b_functions,
                            &mut AnnexBFunction {
                                var_scope: Scope::var_scope((*this).current),
                                name: (*(*fn_).base_function_data.name).name,
                            },
                        );
                    }
                }
                Self::visit_function(
                    this,
                    if fn_.is_null() {
                        std::ptr::null_mut::<FunctionData>()
                    } else {
                        &raw mut (*fn_).base_function_data
                    },
                    fn_ as *mut Node,
                    /* is_arrow= */ false,
                    /* is_expression= */ false,
                );
            }
            NodeKind::VariableDeclaration => {
                Self::visit_variable_declaration(this, Node::cast::<VariableDeclaration>(statement as *mut Node));
            }
            NodeKind::ClassDeclaration => {
                let cls = Node::cast::<ClassDeclaration>(statement as *mut Node);
                if !(*cls).base_class_data.name.is_null() {
                    Self::declare(
                        this,
                        (*cls).base_class_data.name,
                        BindingKind::Class,
                        &raw mut (*cls).base_statement.base,
                        (*this).current,
                    );
                    Self::enter(this, &raw mut (*(*cls).base_class_data.name).base.base);
                }
                Self::visit_class(
                    this,
                    if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data },
                    &raw mut (*cls).base_statement.base,
                    /* is_expression= */ false,
                );
            }
            _ => {
                redline_warn!(
                    c"scope".as_ptr(),
                    c"Unhandled statement kind %s".as_ptr(),
                    node_kind_name((*statement).base.kind)
                );
            }
        }
    }

    #[inline]
    pub unsafe fn has_lexical_declaration(node: *mut Node) -> bool {
        let declaration: *mut VariableDeclaration = if node.is_null() {
            std::ptr::null_mut::<VariableDeclaration>()
        } else {
            Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(node)
        };
        !declaration.is_null() && !matches!((*declaration).declaration_kind, VariableKind::Var)
    }

    #[inline]
    pub unsafe fn visit_for_each(
        this: *mut Self,
        loop_: *mut Statement,
        left: *mut Node,
        right: *mut Expression,
        body: *mut Statement,
    ) {
        let scope: *mut Scope = if Self::has_lexical_declaration(left) {
            Self::new_scope(this, ScopeKind::Block, loop_ as *mut Node)
        } else {
            (*this).current
        };
        let _guard = rt::scoped(ScopeGuard::new(this, scope));
        let declaration = Node::as_::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>(left);
        if !declaration.is_null() {
            Self::visit_variable_declaration(this, declaration);
        } else {
            Self::visit_assignment_target(this, Node::cast::<Expression>(left));
        }
        Self::visit_expression(this, right);
        Self::visit_statement(this, body);
    }

    #[inline]
    pub unsafe fn visit_variable_declaration(this: *mut Self, declaration: *mut VariableDeclaration) {
        Self::enter(this, &raw mut (*declaration).base.base);
        let kind: BindingKind = match (*declaration).declaration_kind {
            VariableKind::Var => BindingKind::Var,
            VariableKind::Let => BindingKind::Let,
            VariableKind::Const => BindingKind::Const,
            VariableKind::Using => BindingKind::Using,
            VariableKind::AwaitUsing => BindingKind::AwaitUsing,
        };
        for declarator in rt::values(
            VectorVariableDeclarator::begin(&raw mut (*declaration).declarations).__i,
            VectorVariableDeclarator::end(&raw mut (*declaration).declarations).__i,
        ) {
            Self::enter(this, declarator as *mut Node);
            Self::visit_binding_pattern(this, (*declarator).target as *mut Node, kind, declarator as *mut Node);
            Self::visit_expression(this, (*declarator).init);
            Self::note_name_inference(this, (*declarator).target as *mut Node, (*declarator).init);
        }
    }

    /// `x = function() {}`, `let x = class {}`, `[x = () => {}] = a`: the
    /// function's `name` property is taken from the binding.
    #[inline]
    pub unsafe fn is_anonymous_function_definition(e: *mut Expression) -> bool {
        if e.is_null() {
            return false;
        }
        match (*e).base.kind {
            NodeKind::ArrowFunctionExpression => true,
            NodeKind::FunctionExpression => {
                (*Node::cast::<FunctionExpression>(e as *mut Node)).base_function_data.name.is_null()
            }
            NodeKind::ClassExpression => {
                (*Node::cast::<ClassExpression>(e as *mut Node)).base_class_data.name.is_null()
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn note_name_inference(this: *mut Self, target: *mut Node, value: *mut Expression) {
        if target.is_null() || !matches!((*target).kind, NodeKind::Identifier) {
            return;
        }
        if !Self::is_anonymous_function_definition(value) {
            return;
        }
        VectorIdentifier::push_back_move_move(&raw mut (*this).names_function_ids, Node::cast::<Identifier>(target));
    }

    /// Declares the identifiers of a binding pattern; default values and
    /// computed keys are expressions evaluated in the current scope.
    #[inline]
    pub unsafe fn visit_binding_pattern(
        this: *mut Self,
        pattern: *mut Node,
        kind: BindingKind,
        declaration: *mut Node,
    ) {
        if pattern.is_null() {
            return;
        }
        Self::enter(this, pattern);
        match (*pattern).kind {
            NodeKind::Identifier => {
                let scope: *mut Scope =
                    if matches!(kind, BindingKind::Var) { Scope::var_scope((*this).current) } else { (*this).current };
                Self::declare(this, Node::cast::<Identifier>(pattern), kind, declaration, scope);
            }
            NodeKind::ObjectPattern => {
                let range = &raw mut (*Node::cast::<ObjectPattern>(pattern)).properties;
                for property in
                    rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i)
                {
                    Self::enter(this, property);
                    let p = Node::as_::<Property, { Property::KIND as u8 }>(property);
                    if !p.is_null() {
                        Self::visit_property_key(this, (*p).key, (*p).computed);
                        Self::visit_binding_pattern(this, (*p).value as *mut Node, kind, declaration);
                    } else {
                        Self::visit_binding_pattern(this, property, kind, declaration);
                    }
                }
            }
            NodeKind::ArrayPattern => {
                let range = &raw mut (*Node::cast::<ArrayPattern>(pattern)).elements;
                for element in rt::values(
                    VectorExpressionPtrAllocator::begin(range).__i,
                    VectorExpressionPtrAllocator::end(range).__i,
                ) {
                    Self::visit_binding_pattern(this, element as *mut Node, kind, declaration);
                }
            }
            NodeKind::AssignmentPattern => {
                let p = Node::cast::<AssignmentPattern>(pattern);
                Self::visit_binding_pattern(this, (*p).left as *mut Node, kind, declaration);
                Self::visit_expression(this, (*p).right);
                Self::note_name_inference(this, (*p).left as *mut Node, (*p).right);
            }
            NodeKind::RestElement => {
                Self::visit_binding_pattern(
                    this,
                    (*Node::cast::<RestElement>(pattern)).argument as *mut Node,
                    kind,
                    declaration,
                );
            }
            _ => {
                // Not a pattern (e.g. a MemberExpression in a sloppy for-in head
                // that the parser let through): treat as an assignment target.
                Self::visit_assignment_target(this, Node::cast::<Expression>(pattern));
            }
        }
    }

    // --- expressions ---

    #[inline]
    pub unsafe fn visit_property_key(this: *mut Self, key: *mut Expression, computed: bool) {
        if key.is_null() {
            return;
        }
        if computed {
            Self::visit_expression(this, key);
            return;
        }
        Self::enter(this, key as *mut Node);
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
        if !id.is_null() {
            Self::note_name(this, (*id).name);
        }
        let id = Node::as_::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>(key as *mut Node);
        if !id.is_null() {
            Self::note_name(this, (*id).name);
        }
    }

    #[inline]
    pub unsafe fn visit_expressions(this: *mut Self, expressions: *const VectorExpressionPtrAllocator) {
        for expression in rt::values(
            VectorExpressionPtrAllocator::begin_const(expressions).__i,
            VectorExpressionPtrAllocator::end_const(expressions).__i,
        ) {
            Self::visit_expression(this, expression);
        }
    }

    /// An expression in assignment-target position: identifiers are writes,
    /// patterns bind nothing (they assign to existing targets).
    #[inline]
    pub unsafe fn visit_assignment_target(this: *mut Self, target: *mut Expression) {
        if target.is_null() {
            return;
        }
        Self::enter(this, target as *mut Node);
        match (*target).base.kind {
            NodeKind::Identifier => {
                Self::reference(this, Node::cast::<Identifier>(target as *mut Node), /* is_write= */ true);
            }
            NodeKind::ObjectPattern => {
                let range = &raw mut (*Node::cast::<ObjectPattern>(target as *mut Node)).properties;
                for property in
                    rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i)
                {
                    Self::enter(this, property);
                    let p = Node::as_::<Property, { Property::KIND as u8 }>(property);
                    if !p.is_null() {
                        Self::visit_property_key(this, (*p).key, (*p).computed);
                        Self::visit_assignment_target(this, (*p).value);
                    } else {
                        Self::visit_assignment_target(this, Node::cast::<Expression>(property));
                    }
                }
            }
            NodeKind::ArrayPattern => {
                let range = &raw mut (*Node::cast::<ArrayPattern>(target as *mut Node)).elements;
                for element in rt::values(
                    VectorExpressionPtrAllocator::begin(range).__i,
                    VectorExpressionPtrAllocator::end(range).__i,
                ) {
                    Self::visit_assignment_target(this, element);
                }
            }
            NodeKind::AssignmentPattern => {
                let p = Node::cast::<AssignmentPattern>(target as *mut Node);
                Self::visit_assignment_target(this, (*p).left);
                Self::visit_expression(this, (*p).right);
                Self::note_name_inference(this, (*p).left as *mut Node, (*p).right);
            }
            NodeKind::RestElement => {
                Self::visit_assignment_target(this, (*Node::cast::<RestElement>(target as *mut Node)).argument);
            }
            _ => {
                Self::visit_expression(this, target);
            }
        }
    }

    #[inline]
    pub unsafe fn visit_expression(this: *mut Self, e: *mut Expression) {
        if e.is_null() {
            return;
        }
        Self::enter(this, e as *mut Node);
        match (*e).base.kind {
            NodeKind::Identifier => {
                Self::reference(this, Node::cast::<Identifier>(e as *mut Node), /* is_write= */ false);
            }
            NodeKind::PrivateIdentifier => {
                Self::note_name(this, (*Node::cast::<PrivateIdentifier>(e as *mut Node)).name);
            }
            NodeKind::NullLiteral
            | NodeKind::BooleanLiteral
            | NodeKind::NumericLiteral
            | NodeKind::BigIntLiteral
            | NodeKind::StringLiteral
            | NodeKind::RegExpLiteral
            | NodeKind::ThisExpression
            | NodeKind::Super
            | NodeKind::MetaProperty => {}
            NodeKind::ArrayExpression => {
                Self::visit_expressions(this, &raw const (*Node::cast::<ArrayExpression>(e as *mut Node)).elements);
            }
            NodeKind::ObjectExpression => {
                let range = &raw mut (*Node::cast::<ObjectExpression>(e as *mut Node)).properties;
                for property in
                    rt::values(VectorNodePtrAllocator::begin(range).__i, VectorNodePtrAllocator::end(range).__i)
                {
                    Self::enter(this, property);
                    let p = Node::as_::<Property, { Property::KIND as u8 }>(property);
                    if !p.is_null() {
                        Self::visit_property_key(this, (*p).key, (*p).computed);
                        Self::visit_expression(this, (*p).value);
                    } else {
                        Self::visit_expression(this, Node::cast::<Expression>(property));
                    }
                }
            }
            NodeKind::FunctionExpression => {
                let p_ = Node::cast::<FunctionExpression>(e as *mut Node);
                Self::visit_function(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data },
                    e as *mut Node,
                    /* is_arrow= */ false,
                    /* is_expression= */ true,
                );
            }
            NodeKind::ArrowFunctionExpression => {
                let p_ = Node::cast::<ArrowFunctionExpression>(e as *mut Node);
                Self::visit_function(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data },
                    e as *mut Node,
                    /* is_arrow= */ true,
                    /* is_expression= */ true,
                );
            }
            NodeKind::ClassExpression => {
                let p_ = Node::cast::<ClassExpression>(e as *mut Node);
                Self::visit_class(
                    this,
                    if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data },
                    e as *mut Node,
                    /* is_expression= */ true,
                );
            }
            NodeKind::UnaryExpression => {
                Self::visit_expression(this, (*Node::cast::<UnaryExpression>(e as *mut Node)).argument);
            }
            NodeKind::UpdateExpression => {
                Self::visit_assignment_target(this, (*Node::cast::<UpdateExpression>(e as *mut Node)).argument);
            }
            NodeKind::BinaryExpression => {
                let b = Node::cast::<BinaryExpression>(e as *mut Node);
                Self::visit_expression(this, (*b).left);
                Self::visit_expression(this, (*b).right);
            }
            NodeKind::LogicalExpression => {
                let l = Node::cast::<LogicalExpression>(e as *mut Node);
                Self::visit_expression(this, (*l).left);
                Self::visit_expression(this, (*l).right);
            }
            NodeKind::AssignmentExpression => {
                let a = Node::cast::<AssignmentExpression>(e as *mut Node);
                Self::visit_assignment_target(this, (*a).left);
                Self::visit_expression(this, (*a).right);
                if matches!(
                    (*a).op,
                    AssignOp::Assign | AssignOp::OrAssign | AssignOp::AndAssign | AssignOp::NullishAssign
                ) {
                    Self::note_name_inference(this, (*a).left as *mut Node, (*a).right);
                }
            }
            NodeKind::MemberExpression => {
                let m = Node::cast::<MemberExpression>(e as *mut Node);
                Self::visit_expression(this, (*m).object);
                Self::visit_property_key(this, (*m).property, (*m).computed);
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast::<ConditionalExpression>(e as *mut Node);
                Self::visit_expression(this, (*c).test);
                Self::visit_expression(this, (*c).consequent);
                Self::visit_expression(this, (*c).alternate);
            }
            NodeKind::CallExpression => {
                let c = Node::cast::<CallExpression>(e as *mut Node);
                let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    if eq(
                        (*callee).name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"eval".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        (*(*this).current).has_direct_eval = true;
                    }
                }
                Self::visit_expression(this, (*c).callee);
                Self::visit_expressions(this, &raw const (*c).arguments);
            }
            NodeKind::NewExpression => {
                let n = Node::cast::<NewExpression>(e as *mut Node);
                Self::visit_expression(this, (*n).callee);
                Self::visit_expressions(this, &raw const (*n).arguments);
            }
            NodeKind::SequenceExpression => {
                Self::visit_expressions(
                    this,
                    &raw const (*Node::cast::<SequenceExpression>(e as *mut Node)).expressions,
                );
            }
            NodeKind::YieldExpression => {
                Self::visit_expression(this, (*Node::cast::<YieldExpression>(e as *mut Node)).argument);
            }
            NodeKind::AwaitExpression => {
                Self::visit_expression(this, (*Node::cast::<AwaitExpression>(e as *mut Node)).argument);
            }
            NodeKind::TemplateLiteral => {
                let t = Node::cast::<TemplateLiteral>(e as *mut Node);
                for quasi in rt::values(
                    VectorTemplateElement::begin(&raw mut (*t).quasis).__i,
                    VectorTemplateElement::end(&raw mut (*t).quasis).__i,
                ) {
                    Self::enter(this, quasi as *mut Node);
                }
                Self::visit_expressions(this, &raw const (*t).expressions);
            }
            NodeKind::TaggedTemplateExpression => {
                let t = Node::cast::<TaggedTemplateExpression>(e as *mut Node);
                Self::visit_expression(this, (*t).tag);
                Self::visit_expression(this, (*t).quasi as *mut Expression);
            }
            NodeKind::ImportExpression => {
                let i = Node::cast::<ImportExpression>(e as *mut Node);
                Self::visit_expression(this, (*i).source);
                Self::visit_expression(this, (*i).options);
            }
            NodeKind::ChainExpression => {
                Self::visit_expression(this, (*Node::cast::<ChainExpression>(e as *mut Node)).expression);
            }
            NodeKind::SpreadElement => {
                Self::visit_expression(this, (*Node::cast::<SpreadElement>(e as *mut Node)).argument);
            }
            NodeKind::NativeCallExpression => {
                Self::visit_expressions(
                    this,
                    &raw const (*Node::cast::<NativeCallExpression>(e as *mut Node)).arguments,
                );
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement => {
                // Patterns only occur in target positions; be robust anyway.
                Self::visit_assignment_target(this, e);
            }
            _ => {
                redline_warn!(
                    c"scope".as_ptr(),
                    c"Unhandled expression kind %s".as_ptr(),
                    node_kind_name((*e).base.kind)
                );
            }
        }
    }

    // --- functions and classes ---

    #[inline]
    pub unsafe fn has_simple_parameters(fn_: *const FunctionData) -> bool {
        let mut begin = VectorExpressionPtrAllocator::begin_const(&raw const (*fn_).params);
        let end = VectorExpressionPtrAllocator::end_const(&raw const (*fn_).params);
        while !eq_wrap_iter_wrap_iter::<*mut Expression>(begin, end) {
            let param = *begin.deref() as *const Expression;
            if param.is_null() || !matches!((*param).base.kind, NodeKind::Identifier) {
                return false;
            }
            __wrap_iter::<*const *mut Expression>::inc(&raw mut begin);
        }
        true
    }

    #[inline]
    pub unsafe fn visit_function(
        this: *mut Self,
        fn_: *mut FunctionData,
        node: *mut Node,
        is_arrow: bool,
        is_expression: bool,
    ) {
        let scope = Self::new_scope(this, if is_arrow { ScopeKind::Arrow } else { ScopeKind::Function }, node);
        (*scope).strict = (*scope).strict || (*fn_).strict;
        (*scope).is_async = (*fn_).is_async;
        (*scope).is_generator = (*fn_).is_generator;
        let _guard = rt::scoped(ScopeGuard::new(this, scope));
        if is_expression && !(*fn_).name.is_null() {
            Self::declare(this, (*fn_).name, BindingKind::FunctionName, node, scope);
            Self::enter(this, &raw mut (*(*fn_).name).base.base);
        }
        for param in rt::values(
            VectorExpressionPtrAllocator::begin(&raw mut (*fn_).params).__i,
            VectorExpressionPtrAllocator::end(&raw mut (*fn_).params).__i,
        ) {
            Self::visit_binding_pattern(this, param as *mut Node, BindingKind::Parameter, node);
        }
        if (*fn_).body.is_null() {
            Self::visit_expression(this, (*fn_).expression_body);
        } else if Self::has_simple_parameters(fn_) {
            Self::visit_block_body(this, (*fn_).body);
        } else {
            // Parameter expressions (defaults, computed keys) must not see the
            // body's declarations: the body gets a var scope of its own.
            let body_scope = Self::new_scope(this, ScopeKind::FunctionBody, &raw mut (*(*fn_).body).base.base);
            let _body_guard = rt::scoped(ScopeGuard::new(this, body_scope));
            for statement in rt::values(
                VectorStatementPtrAllocator::begin(&raw mut (*(*fn_).body).body).__i,
                VectorStatementPtrAllocator::end(&raw mut (*(*fn_).body).body).__i,
            ) {
                let declaration =
                    Node::as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(statement as *mut Node);
                if !declaration.is_null() {
                    if !(*declaration).base_function_data.name.is_null() {
                        raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(
                            RawHashMapStringView::index_key(
                                &raw mut (*this).body_function_names.base,
                                &raw const body_scope,
                            ) as *mut raw_hash_set<FlatHashSetPolicyStringView>,
                            (*(*declaration).base_function_data.name).name,
                        );
                    }
                }
            }
            Self::visit_statements(this, &raw const (*(*fn_).body).body);
        }
    }

    #[inline]
    pub unsafe fn visit_class(this: *mut Self, cls: *mut ClassData, node: *mut Node, is_expression: bool) {
        let scope = Self::new_scope(this, ScopeKind::Class, node);
        (*scope).strict = true;
        let _guard = rt::scoped(ScopeGuard::new(this, scope));
        if is_expression && !(*cls).name.is_null() {
            Self::declare(this, (*cls).name, BindingKind::ClassName, node, scope);
            Self::enter(this, &raw mut (*(*cls).name).base.base);
        }
        // The heritage is evaluated inside the class scope, where the class's
        // own name is in its temporal dead zone (`class x extends x {}`).
        Self::visit_expression(this, (*cls).super_class);
        if (*cls).body.is_null() {
            return;
        }
        Self::enter(this, (*cls).body as *mut Node);
        for member in rt::values(
            VectorNodePtrAllocator::begin(&raw mut (*(*cls).body).members).__i,
            VectorNodePtrAllocator::end(&raw mut (*(*cls).body).members).__i,
        ) {
            Self::enter(this, member);
            match (*member).kind {
                NodeKind::MethodDefinition => {
                    let m = Node::cast::<MethodDefinition>(member);
                    Self::visit_property_key(this, (*m).key, (*m).computed);
                    if !(*m).value.is_null() {
                        Self::visit_function(
                            this,
                            if (*m).value.is_null() {
                                std::ptr::null_mut::<FunctionData>()
                            } else {
                                &raw mut (*(*m).value).base_function_data
                            },
                            (*m).value as *mut Node,
                            /* is_arrow= */ false,
                            /* is_expression= */ false,
                        );
                    }
                }
                NodeKind::PropertyDefinition => {
                    let p = Node::cast::<PropertyDefinition>(member);
                    Self::visit_property_key(this, (*p).key, (*p).computed);
                    if !(*p).value.is_null() {
                        let init_scope = Self::new_scope(this, ScopeKind::FieldInit, p as *mut Node);
                        let _init_guard = rt::scoped(ScopeGuard::new(this, init_scope));
                        Self::visit_expression(this, (*p).value);
                    }
                }
                NodeKind::StaticBlock => {
                    let block = Node::cast::<StaticBlock>(member);
                    let block_scope = Self::new_scope(this, ScopeKind::StaticBlock, block as *mut Node);
                    let _block_guard = rt::scoped(ScopeGuard::new(this, block_scope));
                    Self::visit_statements(this, &raw const (*block).body);
                }
                _ => {}
            }
        }
    }

    // --- resolution ---

    #[inline]
    pub unsafe fn resolve(this: *mut Self) {
        for reference in rt::each(
            VectorPendingReference::begin(&raw mut (*this).pending).__i,
            VectorPendingReference::end(&raw mut (*this).pending).__i,
        ) {
            let mut binding: *mut Binding = std::ptr::null_mut::<Binding>();
            let mut dynamic = false;
            let mut s = (*reference).scope;
            while !s.is_null() {
                if matches!((*s).kind, ScopeKind::With) || (*s).has_direct_eval {
                    dynamic = true;
                }
                let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
                    basic_string_view<i8, CharTraitsI8>,
                    MapSlotTypeBinding,
                    PairStringViewBasicStringViewConstBinding,
                    FlatHashMapPolicyBase,
                    StringHash,
                >(&raw mut (*s).by_name.base.base, &raw const (*(*reference).identifier).name);
                if ne::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                    &raw const it,
                    &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(
                        &raw mut (*s).by_name.base.base,
                    ),
                ) {
                    binding =
                        (*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                            .second;
                    break;
                }
                if eq(
                    (*(*reference).identifier).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) && matches!((*s).kind, ScopeKind::Function)
                {
                    binding = Self::implicit_arguments(this, s);
                    break;
                }
                s = (*s).parent;
            }
            if binding.is_null() {
                VectorIdentifier::push_back(&raw mut (*(*this).analysis).unresolved, (*reference).identifier);
                continue;
            }
            ScopeAnalysis::set_binding_of((*this).analysis, (*reference).identifier, binding);
            VectorIdentifier::push_back(&raw mut (*binding).references, (*reference).identifier);
            if (*reference).is_write {
                (*binding).assigned = true;
            }
            if dynamic {
                (*binding).has_dynamic_reference = true;
            }
        }
    }

    #[inline]
    pub unsafe fn implicit_arguments(this: *mut Self, scope: *mut Scope) -> *mut Binding {
        let binding = ScopeAnalysis::new_binding((*this).analysis);
        (*binding).name = basic_string_view::<i8, CharTraitsI8> {
            __data: c"arguments".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        };
        (*binding).kind = BindingKind::Implicit;
        (*binding).scope = scope;
        VectorBinding::push_back(&raw mut (*scope).bindings, binding);
        *RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyBinding>::index_key_2::<basic_string_view<i8, CharTraitsI8>>(
            &raw mut (*scope).by_name.base,
            &raw const (*binding).name,
        ) = binding;
        binding
    }

    /// Annex B.3.3, second half: whether a block-level function is hoisted
    /// depends on the lexical bindings of the same name between the block and
    /// the function scope, and the hoisted `var` merges with any var-scoped
    /// binding of that name. Pin all of them.
    #[inline]
    pub unsafe fn pin_annex_b_functions(this: *mut Self) {
        for fn_ in rt::each(
            VectorAnnexBFunction::begin(&raw mut (*this).annex_b_functions).__i,
            VectorAnnexBFunction::end(&raw mut (*this).annex_b_functions).__i,
        ) {
            for binding in rt::values(
                VectorBinding::begin(&raw mut (*(*this).analysis).bindings).__i,
                VectorBinding::end(&raw mut (*(*this).analysis).bindings).__i,
            ) {
                if !eq((*binding).name, (*fn_).name) {
                    continue;
                }
                let mut s = (*binding).scope;
                while !s.is_null() {
                    if s == (*fn_).var_scope {
                        (*binding).pinned = true;
                        break;
                    }
                    s = (*s).parent;
                }
            }
        }
    }

    /// Nodes the explicit visitor did not touch (holes, template elements,
    /// ...) inherit the scope of their parent.
    #[inline]
    pub unsafe fn fill_missing_scopes(this: *mut Self, root: *mut Node) {
        walk::<ScopeBuilderFillMissingScopesClosure, ScopeBuilderFillMissingScopesClosure>(
            root,
            &mut ScopeBuilderFillMissingScopesClosure { this_: this },
        );
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilderFillMissingScopesClosure {
    pub this_: *mut ScopeBuilder,
}

#[cfg(feature = "redline")]
impl ScopeBuilderFillMissingScopesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        let mut scope = ScopeAnalysis::scope_of((*(*this).this_).analysis, node);
        if scope.is_null() {
            scope = (*(*this).this_).current;
        }
        for_each_child::<ScopeBuilderFillMissingScopesClosure_2>(
            node,
            &mut ScopeBuilderFillMissingScopesClosure_2 { this_: (*this).this_, scope: &raw mut scope },
        );
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilderFillMissingScopesClosure_2 {
    pub this_: *mut ScopeBuilder,
    pub scope: *mut *mut Scope,
}

#[cfg(feature = "redline")]
impl ScopeBuilderFillMissingScopesClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        ScopeAnalysis::set_scope_if_unset((*(*this).this_).analysis, child, *(*this).scope);
    }
}

#[cfg(feature = "redline")]
impl ScopeBuilder {
    #[inline]
    pub unsafe fn propagate_dynamic(scope: *mut Scope) -> bool {
        let mut dynamic = matches!((*scope).kind, ScopeKind::With) || (*scope).has_direct_eval;
        for child in rt::values(
            VectorScopePtrAllocator::begin(&raw mut (*scope).children).__i,
            VectorScopePtrAllocator::end(&raw mut (*scope).children).__i,
        ) {
            if Self::propagate_dynamic(child) {
                dynamic = true;
            }
        }
        (*scope).dynamic_inside = dynamic;
        dynamic
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for ScopeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder) { ScopeBuilder::destroy(this) }
}

#[cfg(feature = "redline")]
impl Call_2 for ScopeBuilderFillMissingScopesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        ScopeBuilderFillMissingScopesClosure::call(this, node)
    }
}

#[cfg(feature = "redline")]
impl shell_command::Call for ScopeBuilderFillMissingScopesClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { ScopeBuilderFillMissingScopesClosure_2::call(this, child) }
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    // ---------------------------------------------------------------------------

    pub unsafe fn construct(this: *mut Self) {
        (*this).root = std::ptr::null_mut::<Scope>();
        (*this).scope_storage = deque::<Scope>::new();
        (*this).binding_storage = deque::<Binding>::new();
        (*this).scopes = VectorScopePtrAllocator::new();
        (*this).bindings = VectorBinding::new();
        (*this).scope_of = VectorScopePtrAllocator::new();
        (*this).binding_of = VectorBinding::new();
        (*this).id_flags = VectorWasmType::new();
        (*this).unresolved = VectorIdentifier::new();
        (*this).all_names = FlatHashSetStringView::new_2();
    }
}

#[cfg(feature = "redline")]
impl Construct for ScopeAnalysis {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { ScopeAnalysis::construct(this) }
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    pub unsafe fn destroy(this: *mut Self) {
        FlatHashSetStringView::destroy_4::<16>(&raw mut (*this).all_names);
        VectorIdentifier::destroy(&raw mut (*this).unresolved);
        VectorWasmType::destroy(&raw mut (*this).id_flags);
        VectorBinding::destroy(&raw mut (*this).binding_of);
        VectorScopePtrAllocator::destroy(&raw mut (*this).scope_of);
        VectorBinding::destroy(&raw mut (*this).bindings);
        VectorScopePtrAllocator::destroy(&raw mut (*this).scopes);
        deque::<Binding>::destroy_2::<4, 4>(&raw mut (*this).binding_storage);
        deque::<Scope>::destroy_2::<4, 4>(&raw mut (*this).scope_storage);
    }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for ScopeAnalysis {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ScopeAnalysis::destroy(this) }
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    /// Analyzes the whole tree.
    pub unsafe fn analyze(tree: *mut Tree) -> UniquePtrScopeAnalysis {
        let mut analysis = make_unique_2::<Self>();
        let _analysis = rt::guard(&raw mut analysis);
        let ids = Tree::id_limit(tree) as usize;
        VectorScopePtrAllocator::assign_usize(
            &raw mut (*analysis.arrow()).scope_of,
            ids,
            &std::ptr::null_mut::<Scope>(),
        );
        VectorBinding::assign_usize(&raw mut (*analysis.arrow()).binding_of, ids, &std::ptr::null_mut::<Binding>());
        VectorWasmType::assign_usize_usize(&raw mut (*analysis.arrow()).id_flags, ids, &0);
        rt::scoped!(ScopeBuilder, builder = ScopeBuilder::new(analysis.get()));
        ScopeBuilder::build(&raw mut builder, tree);
        core::mem::forget(_analysis);
        analysis
    }

    /// overwrites
    /// The tables are sized for the tree at Analyze() time; a node with a larger
    /// id was created afterwards (not a legal input, but keep the lookups total).
    pub unsafe fn set_scope_of(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if (*node).id as usize >= VectorScopePtrAllocator::size(&raw const (*this).scope_of) {
            VectorScopePtrAllocator::resize_with_x(
                &raw mut (*this).scope_of,
                (*node).id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Scope>(),
            );
        }
        *VectorScopePtrAllocator::index(&raw mut (*this).scope_of, (*node).id as usize) = scope;
    }

    pub unsafe fn set_scope_if_unset(this: *mut Self, node: *const Node, scope: *mut Scope) {
        if Self::scope_of(this, node).is_null() {
            Self::set_scope_of(this, node, scope);
        }
    }

    pub unsafe fn set_binding_of(this: *mut Self, identifier: *const Identifier, binding: *mut Binding) {
        if (*identifier).base.base.id as usize >= VectorBinding::size(&raw const (*this).binding_of) {
            VectorBinding::resize_with_x(
                &raw mut (*this).binding_of,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Binding>(),
            );
        }
        *VectorBinding::index(&raw mut (*this).binding_of, (*identifier).base.base.id as usize) = binding;
    }

    pub unsafe fn add_flag(this: *mut Self, identifier: *const Identifier, flag: IdFlag) {
        if (*identifier).base.base.id as usize >= VectorWasmType::size(&raw const (*this).id_flags) {
            VectorWasmType::resize_with_x_u8(
                &raw mut (*this).id_flags,
                (*identifier).base.base.id.wrapping_add(1) as usize,
                &0,
            );
        }
        *VectorWasmType::index(&raw mut (*this).id_flags, (*identifier).base.base.id as usize) =
            *VectorWasmType::index(&raw mut (*this).id_flags, (*identifier).base.base.id as usize) | flag;
    }

    pub unsafe fn has_flag(this: *const Self, identifier: *const Identifier, flag: IdFlag) -> bool {
        ((*identifier).base.base.id as usize) < VectorWasmType::size(&raw const (*this).id_flags)
            && (*VectorWasmType::index_const(&raw const (*this).id_flags, (*identifier).base.base.id as usize) & flag)
                != 0
    }

    pub unsafe fn new_scope(this: *mut Self) -> *mut Scope {
        VectorScopePtrAllocator::push_back_move_move(
            &raw mut (*this).scopes,
            deque::<Scope>::emplace_back::<4>(&raw mut (*this).scope_storage),
        );
        *VectorScopePtrAllocator::back(&raw mut (*this).scopes)
    }

    pub unsafe fn new_binding(this: *mut Self) -> *mut Binding {
        VectorBinding::push_back_move_move(
            &raw mut (*this).bindings,
            deque::<Binding>::emplace_back::<4>(&raw mut (*this).binding_storage),
        );
        *VectorBinding::back(&raw mut (*this).bindings)
    }

    /// The innermost scope that contains `node` (for scope-introducing nodes:
    /// the scope they introduce). nullptr for nodes not in the analyzed tree.
    pub unsafe fn scope_of(this: *const Self, node: *const Node) -> *mut Scope {
        if ((*node).id as usize) < VectorScopePtrAllocator::size(&raw const (*this).scope_of) {
            *VectorScopePtrAllocator::index_const(&raw const (*this).scope_of, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Scope>()
        }
    }

    /// The binding a reference resolves to, or nullptr for globals and for
    /// identifiers that are not references (property names, labels, ...).
    pub unsafe fn binding_of(this: *const Self, identifier: *const Identifier) -> *mut Binding {
        if ((*identifier).base.base.id as usize) < VectorBinding::size(&raw const (*this).binding_of) {
            *VectorBinding::index_const(&raw const (*this).binding_of, (*identifier).base.base.id as usize)
        } else {
            std::ptr::null_mut::<Binding>()
        }
    }

    /// True if `identifier` is a variable reference (as opposed to a property
    /// name, label or binding identifier).
    pub unsafe fn is_reference(this: *const Self, identifier: *const Identifier) -> bool {
        Self::has_flag(this, identifier, id_flag::IS_REFERENCE)
    }

    /// True if `identifier` declares a binding.
    pub unsafe fn is_declaration(this: *const Self, identifier: *const Identifier) -> bool {
        Self::has_flag(this, identifier, id_flag::IS_DECLARATION)
    }

    pub unsafe fn collect_visible(
        ret: *mut VectorBinding,
        this: *const Self,
        scope: *mut Scope,
        position: i32,
        initialized_only: bool,
    ) {
        *ret = VectorBinding::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetStringView, seen = FlatHashSetStringView::new_2());
        let mut s = scope;
        while !s.is_null() {
            for binding in rt::values(
                VectorBinding::begin(&raw mut (*s).bindings).__i,
                VectorBinding::end(&raw mut (*s).bindings).__i,
            ) {
                if raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                    basic_string_view<i8, CharTraitsI8>,
                    basic_string_view<i8, CharTraitsI8>,
                    FlatHashSetPolicyStringView,
                    StringHash,
                >(&raw const seen.base, &raw const (*binding).name)
                    != 0
                {
                    continue;
                }
                // Hidden inner names (shadowed function expression names).
                let it = raw_hash_set::<FlatHashMapPolicyBinding>::find::<
                    basic_string_view<i8, CharTraitsI8>,
                    MapSlotTypeBinding,
                    PairStringViewBasicStringViewConstBinding,
                    FlatHashMapPolicyBase,
                    StringHash,
                >(&raw mut (*s).by_name.base.base, &raw const (*binding).name);
                if eq_4::<FlatHashMapPolicyBinding, MapSlotTypeBinding>(
                    &raw const it,
                    &raw_hash_set::<FlatHashMapPolicyBinding>::end::<MapSlotTypeBinding>(
                        &raw mut (*s).by_name.base.base,
                    ),
                ) || (*raw_hash_set_iterator::<FlatHashMapPolicyBinding, MapSlotTypeBinding>::arrow(&raw const it))
                    .second
                    != binding
                {
                    continue;
                }
                if initialized_only
                    && Binding::is_lexical(binding)
                    && !(*binding).identifier.is_null()
                    && position >= 0
                    && (*(*binding).identifier).base.base.start > position
                {
                    raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(&raw mut seen.base, (*binding).name); // shadows outer ones all the same (TDZ)
                    continue;
                }
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(&raw mut seen.base, (*binding).name);
                VectorBinding::push_back(ret, binding);
            }
            s = (*s).parent;
        }
        core::mem::forget(_result);
    }
}

/// True if evaluation of code in `inner` is deferred relative to `outer`
/// (a function boundary lies between them), so that a `let` whose
/// initializer contains the code may already be initialized when it runs.
#[cfg(feature = "redline")]
pub unsafe fn crosses_function(inner: *const Scope, outer: *const Scope) -> bool {
    let mut s = inner;
    while !s.is_null() && s != outer {
        if matches!((*s).kind, ScopeKind::Function | ScopeKind::Arrow | ScopeKind::FunctionBody) {
            return true;
        }
        s = (*s).parent;
    }
    false
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    /// All bindings visible to an expression at `node` (i.e. to code replacing
    /// it), innermost first; shadowed bindings are omitted. For
    /// scope-introducing nodes (functions, classes, blocks, loops with lexical
    /// declarations, ...) this is the enclosing scope: code replacing a function
    /// expression does not see its parameters. With `initialized_only`, lexical
    /// bindings declared textually after `node` are omitted, as are `let`/`const`
    /// bindings whose own initializer contains `node` (TDZ approximation).
    pub unsafe fn visible_at(
        ret: *mut VectorBinding,
        this: *const Self,
        mut node: *const Node,
        initialized_only: bool,
    ) {
        let mut scope = Self::scope_of(this, node);
        // A node that introduces a scope is itself evaluated in the enclosing one.
        if !scope.is_null() && (*scope).node as *const Node == node && !(*scope).parent.is_null() {
            scope = (*scope).parent;
        }
        Self::collect_visible(ret, this, scope, (*node).start, initialized_only);
        let _result = rt::guard(ret);
        if !initialized_only || (*node).start < 0 {
            core::mem::forget(_result);
            return;
        }
        // `let x = ...node...`: x is in its TDZ while the initializer runs, unless
        // the node sits in a nested function that runs later.
        VectorBinding::erase_wrap_iter(
            ret,
            __wrap_iter::<*const *mut Binding>::from_ptr(remove_if::<*mut Binding, VisibleAtClosure>(
                VectorBinding::begin(ret),
                VectorBinding::end(ret),
                VisibleAtClosure { node: &raw mut node, scope: &raw mut scope },
            )),
            __wrap_iter::<*const *mut Binding>::from_ptr(VectorBinding::end(ret)),
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VisibleAtClosure {
    pub node: *mut *const Node,
    pub scope: *mut *mut Scope,
}

#[cfg(feature = "redline")]
impl VisibleAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, binding: *mut Binding) -> bool {
        if !Binding::is_lexical(binding) || (*binding).declaration.is_null() {
            return false;
        }
        let declaration = (*binding).declaration as *const Node;
        if !(*declaration).is::<{ VariableDeclarator::KIND as u8 }>() {
            return false;
        }
        if (*declaration).start < 0
            || (*declaration).start > (**(*this).node).start
            || (**(*this).node).end > (*declaration).end
        {
            return false;
        }
        !crosses_function(*(*this).scope, (*binding).scope)
    }
}

#[cfg(feature = "redline")]
impl minimize_command::Call<*mut Binding, bool, 0, (), 0> for VisibleAtClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, binding: *mut Binding) -> bool { VisibleAtClosure::call(this, binding) }
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    /// All bindings visible to a statement inserted into the statement list of
    /// `owner` (Program, BlockStatement, SwitchCase, StaticBlock) at text
    /// position `position` (the end of the preceding statement, or the owner's
    /// start for the first slot): the scope `owner` holds its statements in plus
    /// the enclosing scopes. With `initialized_only`, lexical bindings declared
    /// after `position` are omitted (TDZ approximation).
    pub unsafe fn visible_in(
        ret: *mut VectorBinding,
        this: *const Self,
        owner: *const Node,
        position: i32,
        initialized_only: bool,
    ) {
        Self::collect_visible(ret, this, Self::scope_of(this, owner), position, initialized_only);
    }

    /// True if no binding named `name` is visible at `node` and no reference
    /// to `name` resolves through `node`'s scope chain, i.e. introducing a
    /// declaration of `name` at `node` cannot change the meaning of existing
    /// code.
    pub unsafe fn is_name_free_at(
        this: *const Self,
        node: *const Node,
        name: basic_string_view<i8, CharTraitsI8>,
    ) -> bool {
        let scope = Self::scope_of(this, node);
        if scope.is_null() {
            return raw_hash_set::<FlatHashSetPolicyStringView>::count::<
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                FlatHashSetPolicyStringView,
                StringHash,
            >(&raw const (*this).all_names.base, &raw const name)
                == 0;
        }
        if !Scope::lookup(scope, name).is_null() {
            return false;
        }
        // Any reference to `name` from inside this scope would be captured.
        let mut begin = VectorIdentifier::begin_const(&raw const (*this).unresolved);
        let end = VectorIdentifier::end_const(&raw const (*this).unresolved);
        while !eq_wrap_iter_wrap_iter::<*mut Identifier>(begin, end) {
            'next: {
                let reference = *begin.deref() as *const Identifier;
                if !eq((*reference).name, name) {
                    break 'next;
                }
                let mut s = Self::scope_of(this, &raw const (*reference).base.base);
                while !s.is_null() {
                    if s == scope {
                        return false;
                    }
                    s = (*s).parent;
                }
            }
            __wrap_iter::<*const *mut Identifier>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorBinding::begin_const(&raw const (*this).bindings);
        let end_2 = VectorBinding::end_const(&raw const (*this).bindings);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin_2, end_2) {
            'next: {
                let binding = *begin_2.deref() as *const Binding;
                if !eq((*binding).name, name) {
                    break 'next;
                }
                for reference in rt::values(
                    VectorIdentifier::begin_const(&raw const (*binding).references).__i,
                    VectorIdentifier::end_const(&raw const (*binding).references).__i,
                ) {
                    let mut s = Self::scope_of(this, &raw const (*reference).base.base);
                    while !s.is_null() {
                        if s == scope {
                            return false;
                        }
                        s = (*s).parent;
                    }
                }
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin_2);
        }
        true
    }

    /// A name of the form `<prefix><n>` that occurs nowhere in the program.
    pub unsafe fn fresh_name(
        ret: *mut basic_string<i8>,
        this: *const Self,
        prefix: basic_string_view<i8, CharTraitsI8>,
    ) {
        let mut i: i32 = 0;
        loop {
            {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::construct_with_t(t.p(), prefix, rt::zeroed!(allocator<i8>));
                    add_move_move(ret, t.live(), {
                        to_string(t_2.p(), i);
                        t_2.live()
                    });
                }
                let _candidate = rt::guard(ret);
                if raw_hash_set::<FlatHashSetPolicyStringView>::count_string(&raw const (*this).all_names.base, ret)
                    == 0
                {
                    core::mem::forget(_candidate);
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

/// Renames a binding: all its declaration sites and references. `new_name`
/// is interned in `tree`. The analysis stays consistent (names are updated
/// in place) except for all_names()/FreshName(), which keep the old name.
#[cfg(feature = "redline")]
pub unsafe fn rename_binding(tree: *mut Tree, binding: *mut Binding, new_name: basic_string_view<i8, CharTraitsI8>) {
    let interned = Tree::intern(tree, new_name);
    raw_hash_set::<FlatHashMapPolicyBinding>::erase::<
        basic_string_view<i8, CharTraitsI8>,
        MapSlotTypeBinding,
        PairStringViewBasicStringViewConstBinding,
        FlatHashMapPolicyBase,
        StringHash,
    >(&raw mut (*(*binding).scope).by_name.base.base, &raw const (*binding).name);
    (*binding).name = interned;
    *RawHashMapFlatHashMapPolicy::<FlatHashMapPolicyBinding>::index_key_2::<basic_string_view<i8, CharTraitsI8>>(
        &raw mut (*(*binding).scope).by_name.base,
        &raw const interned,
    ) = binding;
    for identifier in rt::values(
        VectorIdentifier::begin(&raw mut (*binding).declarations).__i,
        VectorIdentifier::end(&raw mut (*binding).declarations).__i,
    ) {
        (*identifier).name = interned;
    }
    for identifier in rt::values(
        VectorIdentifier::begin(&raw mut (*binding).references).__i,
        VectorIdentifier::end(&raw mut (*binding).references).__i,
    ) {
        (*identifier).name = interned;
    }
}

/// Renames every binding that is safe to rename to `<prefix><n>`. Returns
/// the number of renamed bindings. Used as a behavioural self-test of the
/// scope analysis: the renamed program must behave like the original.
#[cfg(feature = "redline")]
pub unsafe fn rename_all_bindings(
    tree: *mut Tree,
    analysis: *mut ScopeAnalysis,
    prefix: basic_string_view<i8, CharTraitsI8>,
    which: RenameScope,
) -> usize {
    let mut renamed: usize = 0;
    let mut counter: i32 = 0;
    let range = ScopeAnalysis::bindings(analysis);
    for binding in rt::values(VectorBinding::begin_const(range).__i, VectorBinding::end_const(range).__i) {
        if !Binding::safe_to_rename(binding) {
            continue;
        }
        let is_function_like = matches!(
            (*binding).kind,
            BindingKind::Function | BindingKind::Class | BindingKind::FunctionName | BindingKind::ClassName
        ) || (*binding).names_function;
        if matches!(which, RenameScope::Variables) && is_function_like {
            continue;
        }
        rt::object!(basic_string<i8>, candidate = <basic_string<i8>>::construct());
        loop {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_move(
                    t_3.p(),
                    {
                        <basic_string<i8>>::construct_with_t(t.p(), prefix, rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    {
                        to_string(t_2.p(), counter);
                        t_2.live()
                    },
                );
                <basic_string<i8>>::assign_move(candidate, t_3.live());
            }
            counter = counter.wrapping_add(1);
            if raw_hash_set::<FlatHashSetPolicyStringView>::count_string(
                ScopeAnalysis::all_names(analysis) as *const raw_hash_set<FlatHashSetPolicyStringView>,
                candidate,
            ) == 0
            {
                break;
            }
        }
        rename_binding(tree, binding, <basic_string<i8>>::to_string_view(candidate));
        renamed = renamed.wrapping_add(1);
    }
    renamed
}

#[cfg(feature = "redline")]
impl ScopeAnalysis {
    /// Human-readable dump (used by `redline parse --scopes`).
    pub unsafe fn dump(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        rt::object!(function_71, dump = function_71::construct::<DumpClosure>(DumpClosure { out: ret, dump }));
        if !(*this).root.is_null() {
            function_71::call_3(dump, (*this).root, 0);
        }
        if !VectorIdentifier::empty(&raw const (*this).unresolved) {
            rt::scoped!(FlatHashSetStringView, names = FlatHashSetStringView::new_2());
            <basic_string<i8>>::add_assign_2(ret, c"globals:".as_ptr());
            let mut begin = VectorIdentifier::begin_const(&raw const (*this).unresolved);
            let end = VectorIdentifier::end_const(&raw const (*this).unresolved);
            while !eq_wrap_iter_wrap_iter::<*mut Identifier>(begin, end) {
                let id = *begin.deref() as *const Identifier;
                if raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(&raw mut names.base, (*id).name).second {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c" %.*s".as_ptr(), rt::va!((*id).name.size() as i32, (*id).name.data()));
                        <basic_string<i8>>::add_assign(ret, t.live());
                    }
                }
                __wrap_iter::<*const *mut Identifier>::inc(&raw mut begin);
            }
            <basic_string<i8>>::add_assign_i8(ret, b'\n' as i8);
        }
        core::mem::forget(_out);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DumpClosure {
    pub out: *mut basic_string<i8>,
    pub dump: *mut function_71,
}

#[cfg(feature = "redline")]
impl DumpClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, scope: *const Scope, indent: i32) {
        <basic_string<i8>>::append_usize((*this).out, (indent as usize).wrapping_mul(2), b' ' as i8);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::add_assign((*this).out, {
                string_printf(
                    t.p(),
                    c"%s scope n%u (%s)%s%s%s%s\n".as_ptr(),
                    rt::va!(
                        scope_kind_name((*scope).kind),
                        (*(*scope).node).id,
                        node_kind_name((*(*scope).node).kind),
                        if (*scope).strict { c" strict".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).is_async { c" async".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).is_generator { c" generator".as_ptr() } else { rt::EMPTY.as_ptr() },
                        if (*scope).has_direct_eval { c" direct-eval".as_ptr() } else { rt::EMPTY.as_ptr() }
                    ),
                );
                t.live()
            });
        }
        let mut begin = VectorBinding::begin_const(&raw const (*scope).bindings);
        let end = VectorBinding::end_const(&raw const (*scope).bindings);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            let binding = *begin.deref() as *const Binding;
            <basic_string<i8>>::append_usize(
                (*this).out,
                (indent as usize).wrapping_mul(2).wrapping_add(2),
                b' ' as i8,
            );
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::add_assign((*this).out, {
                    string_printf(
                        t.p(),
                        c"%s %.*s".as_ptr(),
                        rt::va!(
                            binding_kind_name((*binding).kind),
                            (*binding).name.size() as i32,
                            (*binding).name.data()
                        ),
                    );
                    t.live()
                });
            }
            if !(*binding).identifier.is_null() {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::add_assign((*this).out, {
                        string_printf(t.p(), c" (n%u)".as_ptr(), rt::va!((*(*binding).identifier).base.base.id));
                        t.live()
                    });
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::add_assign((*this).out, {
                    string_printf(
                        t.p(),
                        c": %zu refs%s%s%s".as_ptr(),
                        rt::va!(
                            VectorIdentifier::size(&raw const (*binding).references),
                            if (*binding).assigned { c", assigned".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if (*binding).names_function { c", names-function".as_ptr() } else { rt::EMPTY.as_ptr() },
                            if Binding::safe_to_rename(binding) { rt::EMPTY.as_ptr() } else { c", pinned".as_ptr() }
                        ),
                    );
                    t.live()
                });
            }
            if !VectorIdentifier::empty(&raw const (*binding).references) {
                <basic_string<i8>>::add_assign_2((*this).out, c" [".as_ptr());
                let mut i: usize = 0;
                while i < VectorIdentifier::size(&raw const (*binding).references) && i < 8 {
                    if i > 0 {
                        <basic_string<i8>>::add_assign_i8((*this).out, b' ' as i8);
                    }
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::add_assign((*this).out, {
                            string_printf(
                                t.p(),
                                c"n%u".as_ptr(),
                                rt::va!(
                                    (**VectorIdentifier::index_const(&raw const (*binding).references, i)).base.base.id
                                ),
                            );
                            t.live()
                        });
                    }
                    i += 1;
                }
                if VectorIdentifier::size(&raw const (*binding).references) > 8 {
                    <basic_string<i8>>::add_assign_2((*this).out, c" ...".as_ptr());
                }
                <basic_string<i8>>::add_assign_i8((*this).out, b']' as i8);
            }
            <basic_string<i8>>::add_assign_i8((*this).out, b'\n' as i8);
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        let mut begin_2 = VectorScopePtrAllocator::begin_const(&raw const (*scope).children);
        let end_2 = VectorScopePtrAllocator::end_const(&raw const (*scope).children);
        while !eq_wrap_iter_wrap_iter::<*mut Scope>(begin_2, end_2) {
            let child = *begin_2.deref() as *const Scope;
            function_71::call_3((*this).dump, child, indent.wrapping_add(1));
            __wrap_iter::<*const *mut Scope>::inc(&raw mut begin_2);
        }
    }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *const Self, true_target: T, distance: U);
}

#[cfg(feature = "redline")]
impl Call<*const Scope, i32> for DumpClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, scope: *const Scope, indent: i32) { DumpClosure::call(this, scope, indent) }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/scope.cc, experimental/redline/fast/scope.h

use crate::experimental::redline::base::log::{redline_warn, string_printf};
use crate::experimental::redline::copies::lib::memory::make_unique_scope_analysis;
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
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::New;
use crate::lib::algorithm::remove_if;
use crate::lib::deque::deque;
use crate::lib::functional::{__policy_storage, function_5};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::string::{add_string_string, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapBinding, FlatHashMapPolicy, FlatHashMapStringView,
};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetStringView};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqHash, StringHash};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorScope, RawHashSetIteratorStringView, eq_2, ne_2, ne_const_iterator_2, raw_hash_set_2,
};
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binding {
    pub name: string_view,
    pub kind: BindingKind,
    pub scope: Ptr<Scope>,
    /// The Identifier node that declares the binding (nullptr for Implicit).
    pub identifier: Ptr<Identifier>,
    /// The declaring statement/parameter/function node (nullptr for Implicit).
    pub declaration: Ptr<Node>,
    /// Every declaring identifier (`var x; var x;` has two), first one is
    /// `identifier`.
    pub declarations: vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>,
    /// All reference sites, in source order (reads, writes, updates).
    pub references: vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>,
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

impl Binding {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::new(),
            kind: BindingKind::Var,
            scope: Ptr::null(),
            identifier: Ptr::null(),
            declaration: Ptr::null(),
            declarations: vector::new(),
            references: vector::new(),
            assigned: false,
            has_dynamic_reference: false,
            pinned: false,
            names_function: false,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.references.destroy();
        self.declarations.destroy();
    }
}

rt::forward!(Binding as New: new() -> Self = Self::new);

impl Binding {
    #[inline]
    pub unsafe fn is_lexical(&self) -> bool {
        matches!(
            self.kind,
            BindingKind::Let | BindingKind::Const | BindingKind::Using | BindingKind::AwaitUsing | BindingKind::Class
        )
    }

    #[inline]
    pub unsafe fn is_constant(&self) -> bool {
        matches!(
            self.kind,
            BindingKind::Const
                | BindingKind::Using
                | BindingKind::AwaitUsing
                | BindingKind::FunctionName
                | BindingKind::ClassName
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Scope {
    pub kind: ScopeKind,
    pub parent: Ptr<Scope>,
    /// The node that introduced the scope (Program, function, block, ...).
    pub node: Ptr<Node>,
    pub children: vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
    /// Bindings in declaration order.
    pub bindings: vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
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

impl Scope {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: ScopeKind::Block,
            parent: Ptr::null(),
            node: Ptr::null(),
            children: vector::new(),
            bindings: vector::new(),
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
    pub unsafe fn destroy(&self) {
        self.by_name.destroy::<24>();
        self.bindings.destroy();
        self.children.destroy();
    }
}

rt::forward!(Scope as New: new() -> Self = Self::new);

impl Scope {
    /// True for scopes that can declare `var`s: script, function (or its
    /// separate body scope), static block, field initializer.
    #[inline]
    pub unsafe fn is_var_scope(&self) -> bool {
        matches!(
            self.kind,
            ScopeKind::Script
                | ScopeKind::Function
                | ScopeKind::Arrow
                | ScopeKind::FunctionBody
                | ScopeKind::StaticBlock
                | ScopeKind::FieldInit
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeAnalysis {
    pub root: Ptr<Scope>,
    /// Object storage: a deque keeps addresses stable without one heap
    /// allocation per object. scopes_/bindings_ list the same objects in
    /// creation order.
    pub scope_storage: deque<Scope>,
    pub binding_storage: deque<Binding>,
    pub scopes: vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
    pub bindings: vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
    /// by Node::id
    pub scope_of: vector<Ptr<Scope>, allocator<Ptr<Scope>>>,
    /// by Node::id
    pub binding_of: vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
    /// by Node::id, IdFlag bits
    pub id_flags: vector<u8, allocator<u8>>,
    pub unresolved: vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>,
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

impl ScopeAnalysis {
    #[inline]
    pub unsafe fn root(&self) -> Ptr<Scope> { self.root }

    /// All scopes / bindings in creation order (pre-order of the tree).
    #[inline]
    pub unsafe fn scopes(&self) -> Ptr<vector<Ptr<Scope>, allocator<Ptr<Scope>>>> { self.scopes.p() }

    #[inline]
    pub unsafe fn bindings(&self) -> Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>> { self.bindings.p() }

    /// Reference identifiers that resolve to no binding (globals/builtins).
    #[inline]
    pub unsafe fn unresolved(&self) -> Ptr<vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>> { self.unresolved.p() }

    /// Every identifier name in the program (declarations, references,
    /// property names, labels).
    #[inline]
    pub unsafe fn all_names(&self) -> Ptr<FlatHashSetStringView> { self.all_names.p() }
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

pub unsafe fn scope_kind_name(kind: ScopeKind) -> Ptr<i8> {
    match kind {
        ScopeKind::Script => c"script".p(),
        ScopeKind::Function => c"function".p(),
        ScopeKind::Arrow => c"arrow".p(),
        ScopeKind::FunctionBody => c"function-body".p(),
        ScopeKind::Block => c"block".p(),
        ScopeKind::Catch => c"catch".p(),
        ScopeKind::Class => c"class".p(),
        ScopeKind::StaticBlock => c"static-block".p(),
        ScopeKind::FieldInit => c"field-init".p(),
        ScopeKind::With => c"with".p(),
    }
}

pub unsafe fn binding_kind_name(kind: BindingKind) -> Ptr<i8> {
    match kind {
        BindingKind::Var => c"var".p(),
        BindingKind::Let => c"let".p(),
        BindingKind::Const => c"const".p(),
        BindingKind::Using => c"using".p(),
        BindingKind::AwaitUsing => c"await-using".p(),
        BindingKind::Function => c"function".p(),
        BindingKind::Class => c"class".p(),
        BindingKind::Parameter => c"param".p(),
        BindingKind::CatchParameter => c"catch-param".p(),
        BindingKind::FunctionName => c"function-name".p(),
        BindingKind::ClassName => c"class-name".p(),
        BindingKind::Implicit => c"implicit".p(),
    }
}

impl Binding {
    /// True if renaming the binding and all its references cannot change the
    /// program's meaning: no dynamic scoping involved, not `arguments`, not a
    /// script-level binding (those are reachable by name from other scripts,
    /// `new Function` bodies and indirect eval), no Annex B interaction.
    pub unsafe fn safe_to_rename(&self) -> bool {
        if matches!(self.kind, BindingKind::Implicit) {
            return false;
        }
        if self.pinned || self.has_dynamic_reference {
            return false;
        }
        if self.scope.is_null() {
            return false;
        }
        if self.scope.is_dynamic() || self.scope.dynamic_inside {
            return false;
        }
        // Declaring `arguments` changes whether and where the arguments object
        // exists; leave the name alone in either direction.
        if eq(self.name, string_view::of(c"arguments")) {
            return false;
        }
        // Script-level bindings are reachable by name from outside the program
        // text: other scripts, `new Function` bodies, indirect eval, and for
        // `var`/function declarations also as properties of the global object.
        if matches!(self.scope.kind, ScopeKind::Script) {
            return false;
        }
        true
    }
}

impl Scope {
    /// True if names in this scope or an enclosing one may be resolved
    /// dynamically (`with`, direct eval).
    pub unsafe fn is_dynamic(&self) -> bool {
        let mut s = self.p();
        while !s.is_null() {
            if matches!(s.kind, ScopeKind::With) || s.has_direct_eval {
                return true;
            }
            s = s.parent;
        }
        false
    }

    /// The nearest enclosing function-like scope (or the script scope).
    pub unsafe fn var_scope_mut(&self) -> Ptr<Self> {
        let mut s = self.p();
        while !s.is_var_scope() && !s.parent.is_null() {
            s = s.parent;
        }
        s
    }

    pub unsafe fn var_scope(&self) -> Ptr<Self> { self.var_scope_mut() }

    /// The nearest enclosing non-arrow function scope, or nullptr at the
    /// script level: where `this`/`arguments`/`new.target` come from.
    pub unsafe fn this_scope(&self) -> Ptr<Self> {
        let mut s = self.p();
        while !s.is_null() {
            if matches!(s.kind, ScopeKind::Function | ScopeKind::StaticBlock | ScopeKind::FieldInit) {
                return s;
            }
            s = s.parent;
        }
        Ptr::null()
    }

    pub unsafe fn lookup(&self, name: string_view) -> Ptr<Binding> {
        let mut s = self.p();
        while !s.is_null() {
            let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                StringHash,
            >(&s.by_name, name.p());
            if ne_const_iterator_2(
                it.p(),
                Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end::<
                    map_slot_type<string_view, Ptr<Binding>>,
                >(&s.by_name)),
            ) {
                return it.arrow().second;
            }
            s = s.parent;
        }
        Ptr::null()
    }

    pub unsafe fn depth(&self) -> i32 {
        let mut depth: i32 = 0;
        let mut s = self.parent;
        while !s.is_null() {
            depth = depth.wrapping_add(1);
            s = s.parent;
        }
        depth
    }
}

/// Collects the binding identifiers of a pattern (Identifier, ObjectPattern,
/// ArrayPattern, AssignmentPattern, RestElement) in source order. Default
/// value expressions and computed keys are not descended into.
pub unsafe fn collect_bound_identifiers(
    pattern: Ptr<Node>,
    out: Ptr<vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>>,
) {
    if pattern.is_null() {
        return;
    }
    match pattern.kind {
        NodeKind::Identifier => {
            out.push_back_move((*pattern).cast_mut::<Identifier>());
        }
        NodeKind::ObjectPattern => {
            let range = (*pattern).cast_mut::<ObjectPattern>().properties.p();
            for property in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                let p = property.as_mut::<Property, { Property::KIND as u8 }>();
                if !p.is_null() {
                    collect_bound_identifiers(p.value.cast(), out);
                } else {
                    collect_bound_identifiers(property, out);
                }
            }
        }
        NodeKind::ArrayPattern => {
            let range = (*pattern).cast_mut::<ArrayPattern>().elements.p();
            for element in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                collect_bound_identifiers(element.cast(), out);
            }
        }
        NodeKind::AssignmentPattern => {
            collect_bound_identifiers((*pattern).cast_mut::<AssignmentPattern>().left.cast(), out);
        }
        NodeKind::RestElement => {
            collect_bound_identifiers((*pattern).cast_mut::<RestElement>().argument.cast(), out);
        }
        _ => {}
    }
}

// ---------------------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeBuilder {
    pub analysis: Ptr<ScopeAnalysis>,
    pub current: Ptr<Scope>,
    pub pending: vector<PendingReference, allocator<PendingReference>>,
    pub annex_b_functions: vector<AnnexBFunction, allocator<AnnexBFunction>>,
    pub names_function_ids: vector<Ptr<Identifier>, allocator<Ptr<Identifier>>>,
    /// Names of the function declarations directly in a FunctionBody scope.
    pub body_function_names: FlatHashMapStringView,
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.body_function_names.destroy_2();
        self.names_function_ids.destroy();
        self.annex_b_functions.destroy();
        self.pending.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PendingReference {
    pub identifier: Ptr<Identifier>,
    pub scope: Ptr<Scope>,
    pub is_write: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScopeGuard {
    pub builder: Ptr<ScopeBuilder>,
    pub saved: Ptr<Scope>,
}

impl ScopeGuard {
    #[inline]
    pub unsafe fn new(builder: Ptr<ScopeBuilder>, scope: Ptr<Scope>) -> Self {
        let this = Self { builder, saved: builder.current };
        this.builder.m().current = scope;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.builder.m().current = self.saved; }
}

impl rt::Destroy for ScopeGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeGuard) { ScopeGuard::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnexBFunction {
    pub var_scope: Ptr<Scope>,
    pub name: string_view,
}

impl ScopeBuilder {
    #[inline]
    pub unsafe fn new(analysis: Ptr<ScopeAnalysis>) -> Self {
        Self {
            analysis,
            current: Ptr::null(),
            pending: vector::new(),
            annex_b_functions: vector::new(),
            names_function_ids: vector::new(),
            body_function_names: FlatHashMapStringView::new(),
        }
    }

    #[inline]
    pub unsafe fn build(&self, tree: Ptr<Tree>) {
        let program = tree.root();
        let root = self.new_scope(ScopeKind::Script, program.cast());
        root.m().strict = program.strict;
        self.analysis.m().root = root;
        self.m().current = root;
        for statement in rt::values(program.body.begin_mut().__i, program.body.end_mut().__i) {
            self.visit_statement(statement);
        }
        self.resolve();
        self.pin_annex_b_functions();
        for identifier in rt::values(self.names_function_ids.begin_mut().__i, self.names_function_ids.end_mut().__i) {
            let binding = self.analysis.binding_of(identifier);
            if !binding.is_null() {
                binding.m().names_function = true;
            }
        }
        self.fill_missing_scopes(program.cast());
        Self::propagate_dynamic(root);
    }

    // --- scopes and bindings ---

    #[inline]
    pub unsafe fn new_scope(&self, kind: ScopeKind, node: Ptr<Node>) -> Ptr<Scope> {
        let scope = self.analysis.new_scope();
        scope.m().kind = kind;
        scope.m().node = node;
        scope.m().parent = self.current;
        scope.m().start = node.start;
        scope.m().end = node.end;
        if !self.current.is_null() {
            scope.m().strict = self.current.strict;
            scope.m().is_async = self.current.is_async;
            scope.m().is_generator = self.current.is_generator;
            self.current.children.push_back_copy(scope);
        }
        if !node.is_null() {
            self.analysis.set_scope_of(node, scope);
        }
        scope
    }

    #[inline]
    pub unsafe fn enter(&self, node: Ptr<Node>) {
        if !node.is_null() {
            self.analysis.set_scope_if_unset(node, self.current);
        }
    }

    #[inline]
    pub unsafe fn note_name(&self, name: string_view) {
        raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
            &self.analysis.all_names,
            name,
        );
    }

    #[inline]
    pub unsafe fn declare(
        &self,
        identifier: Ptr<Identifier>,
        kind: BindingKind,
        declaration: Ptr<Node>,
        scope: Ptr<Scope>,
    ) -> Ptr<Binding> {
        self.note_name(identifier.name);
        self.analysis.add_flag(identifier, id_flag::IS_DECLARATION);
        if matches!(kind, BindingKind::Var) {
            let merged = self.var_merge_target(identifier.name, scope);
            if !merged.is_null() {
                merged.declarations.push_back_copy(identifier);
                self.analysis.set_binding_of(identifier, merged);
                self.pin_catch_parameter_redeclaration(merged);
                return merged;
            }
        }
        let mut result: Ptr<Binding> = Ptr::null();
        let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
            string_view,
            map_slot_type<string_view, Ptr<Binding>>,
            StringHash,
        >(&scope.by_name, identifier.name.p());
        if ne_2(
            it.p(),
            Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                map_slot_type<string_view, Ptr<Binding>>,
            >(&scope.by_name)),
        ) {
            let existing = it.arrow().second;
            let existing_is_inner_name = matches!(existing.kind, BindingKind::FunctionName | BindingKind::ClassName);
            if !existing_is_inner_name {
                // Redeclaration (`var x; var x;`, or an early error we tolerate):
                // one binding, several declaration sites. `var x; function x(){}`
                // is a function binding (its name is observable).
                existing.declarations.push_back_copy(identifier);
                if matches!(kind, BindingKind::Function) && matches!(existing.kind, BindingKind::Var) {
                    existing.m().kind = BindingKind::Function;
                }
                self.analysis.set_binding_of(identifier, existing);
                result = existing;
            }
            // Parameters and body declarations shadow a function expression's
            // own name; keep the inner-name binding around but hide it.
        }
        if result.is_null() {
            let binding = self.analysis.new_binding();
            binding.m().name = identifier.name;
            binding.m().kind = kind;
            binding.m().scope = scope;
            binding.m().identifier = identifier;
            binding.m().declaration = declaration;
            binding.declarations.push_back_copy(identifier);
            result = binding;
            scope.bindings.push_back_copy(result);
            *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>>>::index_flat_hash_map_policy::<string_view, Ptr<Binding>, string_view, RawHashSetIteratorStringView>(&scope.by_name, result.name.p()).m() = result;
            self.analysis.set_binding_of(identifier, result);
        }
        if matches!(kind, BindingKind::Var) {
            self.pin_catch_parameter_redeclaration(result);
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
    pub unsafe fn var_merge_target(&self, name: string_view, var_scope: Ptr<Scope>) -> Ptr<Binding> {
        let mut function_scope = var_scope;
        if matches!(var_scope.kind, ScopeKind::FunctionBody) {
            function_scope = var_scope.parent;
            let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                StringHash,
            >(&function_scope.by_name, name.p());
            if ne_2(
                it.p(),
                Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                    map_slot_type<string_view, Ptr<Binding>>,
                >(&function_scope.by_name)),
            ) && matches!(it.arrow().second.kind, BindingKind::Parameter)
            {
                // Unless a function declaration in the body owns the name: then
                // the body binding starts out as that function, not the parameter.
                let names = raw_hash_set_2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>::find_mut::<
                    Ptr<Scope>,
                    map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
                    HashEqHash<Ptr<Scope>>,
                >(&self.body_function_names, var_scope.p());
                if eq_2(
                    names.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>::end_mut::<
                        map_slot_type<Ptr<Scope>, FlatHashSetStringView>,
                    >(&self.body_function_names)),
                ) || raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(
                    &names.arrow().second,
                    name.p(),
                ) == 0
                {
                    return it.arrow().second;
                }
            }
        }
        if eq(name, string_view::of(c"arguments")) && matches!(function_scope.kind, ScopeKind::Function) {
            let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
                string_view,
                map_slot_type<string_view, Ptr<Binding>>,
                StringHash,
            >(&function_scope.by_name, name.p());
            if eq_2(
                it.p(),
                Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                    map_slot_type<string_view, Ptr<Binding>>,
                >(&function_scope.by_name)),
            ) {
                return self.implicit_arguments(function_scope);
            }
            if matches!(it.arrow().second.kind, BindingKind::Implicit) {
                return it.arrow().second;
            }
        }
        Ptr::null()
    }

    /// Annex B.3.4: `var e` inside `catch (e)` is allowed in sloppy and strict
    /// code alike; the declaration hoists as usual but its initializer assigns
    /// the catch parameter. Neither binding can be renamed on its own.
    #[inline]
    pub unsafe fn pin_catch_parameter_redeclaration(&self, var_binding: Ptr<Binding>) {
        let mut s = self.current;
        while !s.is_null() && s != var_binding.scope {
            'next: {
                if !matches!(s.kind, ScopeKind::Catch) {
                    break 'next;
                }
                let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
                    string_view,
                    map_slot_type<string_view, Ptr<Binding>>,
                    StringHash,
                >(&s.by_name, var_binding.name.p());
                if ne_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                        map_slot_type<string_view, Ptr<Binding>>,
                    >(&s.by_name)),
                ) && matches!(it.arrow().second.kind, BindingKind::CatchParameter)
                {
                    it.arrow().second.m().pinned = true;
                    var_binding.m().pinned = true;
                }
            }
            s = s.parent;
        }
    }

    #[inline]
    pub unsafe fn reference(&self, identifier: Ptr<Identifier>, is_write: bool) {
        self.note_name(identifier.name);
        self.enter(identifier.base.base.p());
        self.analysis.add_flag(identifier, id_flag::IS_REFERENCE);
        self.pending.push_back(Ptr::to(&mut PendingReference { identifier, scope: self.current, is_write }));
    }

    // --- statements ---

    #[inline]
    pub unsafe fn visit_statements(&self, statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) {
        for statement in rt::values(statements.begin().__i, statements.end().__i) {
            self.visit_statement(statement);
        }
    }

    #[inline]
    pub unsafe fn visit_block_body(&self, block: Ptr<BlockStatement>) {
        // The statements of a block whose scope was already created.
        self.enter(block.base.base.p());
        self.visit_statements(block.body.p());
    }

    #[inline]
    pub unsafe fn visit_block(&self, block: Ptr<BlockStatement>) {
        let scope = self.new_scope(ScopeKind::Block, block.base.base.p());
        let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
        self.visit_statements(block.body.p());
    }

    #[inline]
    pub unsafe fn visit_statement(&self, statement: Ptr<Statement>) {
        if statement.is_null() {
            return;
        }
        self.enter(statement.cast());
        match statement.kind {
            NodeKind::ExpressionStatement => {
                self.visit_expression((*statement).cast_mut::<ExpressionStatement>().expression);
            }
            NodeKind::BlockStatement => {
                self.visit_block((*statement).cast_mut::<BlockStatement>());
            }
            NodeKind::EmptyStatement | NodeKind::DebuggerStatement => {}
            NodeKind::WithStatement => {
                let s = (*statement).cast_mut::<WithStatement>();
                self.visit_expression(s.object);
                let scope = self.new_scope(ScopeKind::With, s.cast());
                let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
                self.visit_statement(s.body);
            }
            NodeKind::ReturnStatement => {
                self.visit_expression((*statement).cast_mut::<ReturnStatement>().argument);
            }
            NodeKind::ThrowStatement => {
                self.visit_expression((*statement).cast_mut::<ThrowStatement>().argument);
            }
            NodeKind::LabeledStatement => {
                let s = (*statement).cast_mut::<LabeledStatement>();
                self.note_name(s.label.name);
                self.enter(s.label.base.base.p());
                self.visit_statement(s.body);
            }
            NodeKind::BreakStatement => {
                let s = (*statement).cast_mut::<BreakStatement>();
                if !s.label.is_null() {
                    self.note_name(s.label.name);
                    self.enter(s.label.base.base.p());
                }
            }
            NodeKind::ContinueStatement => {
                let s = (*statement).cast_mut::<ContinueStatement>();
                if !s.label.is_null() {
                    self.note_name(s.label.name);
                    self.enter(s.label.base.base.p());
                }
            }
            NodeKind::IfStatement => {
                let s = (*statement).cast_mut::<IfStatement>();
                self.visit_expression(s.test);
                self.visit_statement(s.consequent);
                self.visit_statement(s.alternate);
            }
            NodeKind::SwitchStatement => {
                let s = (*statement).cast_mut::<SwitchStatement>();
                self.visit_expression(s.discriminant);
                let scope = self.new_scope(ScopeKind::Block, s.cast());
                let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
                for switch_case in rt::values(s.cases.begin_mut().__i, s.cases.end_mut().__i) {
                    self.enter(switch_case.cast());
                    self.visit_expression(switch_case.test);
                    self.visit_statements(switch_case.consequent.p());
                }
            }
            NodeKind::TryStatement => {
                let s = (*statement).cast_mut::<TryStatement>();
                self.visit_block(s.block);
                if !s.handler.is_null() {
                    let scope = self.new_scope(ScopeKind::Catch, s.handler.cast());
                    let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
                    if !s.handler.param.is_null() {
                        self.visit_binding_pattern(
                            s.handler.param.cast(),
                            BindingKind::CatchParameter,
                            s.handler.cast(),
                        );
                    }
                    self.visit_block(s.handler.body);
                }
                if !s.finalizer.is_null() {
                    self.visit_block(s.finalizer);
                }
            }
            NodeKind::WhileStatement => {
                let s = (*statement).cast_mut::<WhileStatement>();
                self.visit_expression(s.test);
                self.visit_statement(s.body);
            }
            NodeKind::DoWhileStatement => {
                let s = (*statement).cast_mut::<DoWhileStatement>();
                self.visit_statement(s.body);
                self.visit_expression(s.test);
            }
            NodeKind::ForStatement => {
                let s = (*statement).cast_mut::<ForStatement>();
                let scope: Ptr<Scope> = if Self::has_lexical_declaration(s.init) {
                    self.new_scope(ScopeKind::Block, s.cast())
                } else {
                    self.current
                };
                let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
                if !s.init.is_null() {
                    let declaration = s.init.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
                    if !declaration.is_null() {
                        self.visit_variable_declaration(declaration);
                    } else {
                        self.visit_expression((*s.init).cast_mut::<Expression>());
                    }
                }
                self.visit_expression(s.test);
                self.visit_expression(s.update);
                self.visit_statement(s.body);
            }
            NodeKind::ForInStatement => {
                let s = (*statement).cast_mut::<ForInStatement>();
                self.visit_for_each(s.cast(), s.left, s.right, s.body);
            }
            NodeKind::ForOfStatement => {
                let s = (*statement).cast_mut::<ForOfStatement>();
                self.visit_for_each(s.cast(), s.left, s.right, s.body);
            }
            NodeKind::FunctionDeclaration => {
                let fn_ = (*statement).cast_mut::<FunctionDeclaration>();
                if !rt::base_after!(fn_, Statement, FunctionData).name.is_null() {
                    let binding = self.declare(
                        rt::base_after!(fn_, Statement, FunctionData).name,
                        BindingKind::Function,
                        fn_.cast(),
                        self.current,
                    );
                    self.enter(rt::base_after!(fn_, Statement, FunctionData).name.base.base.p());
                    // Annex B.3.3: in sloppy code a plain function declared in a block
                    // is also hoisted as a `var` to the enclosing function scope,
                    // unless a lexical declaration of the same name is in the way.
                    if !self.current.strict
                        && !self.current.is_var_scope()
                        && !rt::base_after!(fn_, Statement, FunctionData).is_async
                        && !rt::base_after!(fn_, Statement, FunctionData).is_generator
                    {
                        binding.m().pinned = true;
                        self.annex_b_functions.push_back(Ptr::to(&mut AnnexBFunction {
                            var_scope: self.current.var_scope_mut(),
                            name: rt::base_after!(fn_, Statement, FunctionData).name.name,
                        }));
                    }
                }
                self.visit_function(
                    if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Statement>()).cast() },
                    fn_.cast(),
                    /* is_arrow= */ false,
                    /* is_expression= */ false,
                );
            }
            NodeKind::VariableDeclaration => {
                self.visit_variable_declaration((*statement).cast_mut::<VariableDeclaration>());
            }
            NodeKind::ClassDeclaration => {
                let cls = (*statement).cast_mut::<ClassDeclaration>();
                if !rt::base_after!(cls, Statement, ClassData).name.is_null() {
                    self.declare(
                        rt::base_after!(cls, Statement, ClassData).name,
                        BindingKind::Class,
                        cls.cast(),
                        self.current,
                    );
                    self.enter(rt::base_after!(cls, Statement, ClassData).name.base.base.p());
                }
                self.visit_class(
                    if cls.is_null() { Ptr::null() } else { cls.cast::<u8>().add(size_of::<Statement>()).cast() },
                    cls.cast(),
                    /* is_expression= */ false,
                );
            }
            _ => {
                redline_warn!(c"scope".p(), c"Unhandled statement kind %s".p(), node_kind_name(statement.kind));
            }
        }
    }

    #[inline]
    pub unsafe fn has_lexical_declaration(node: Ptr<Node>) -> bool {
        let declaration: Ptr<VariableDeclaration> = if node.is_null() {
            Ptr::null()
        } else {
            node.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>()
        };
        !declaration.is_null() && !matches!(declaration.declaration_kind, VariableKind::Var)
    }

    #[inline]
    pub unsafe fn visit_for_each(
        &self,
        loop_: Ptr<Statement>,
        left: Ptr<Node>,
        right: Ptr<Expression>,
        body: Ptr<Statement>,
    ) {
        let scope: Ptr<Scope> = if Self::has_lexical_declaration(left) {
            self.new_scope(ScopeKind::Block, loop_.cast())
        } else {
            self.current
        };
        let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
        let declaration = left.as_mut::<VariableDeclaration, { VariableDeclaration::KIND as u8 }>();
        if !declaration.is_null() {
            self.visit_variable_declaration(declaration);
        } else {
            self.visit_assignment_target((*left).cast_mut::<Expression>());
        }
        self.visit_expression(right);
        self.visit_statement(body);
    }

    #[inline]
    pub unsafe fn visit_variable_declaration(&self, declaration: Ptr<VariableDeclaration>) {
        self.enter(declaration.base.base.p());
        let kind: BindingKind = match declaration.declaration_kind {
            VariableKind::Var => BindingKind::Var,
            VariableKind::Let => BindingKind::Let,
            VariableKind::Const => BindingKind::Const,
            VariableKind::Using => BindingKind::Using,
            VariableKind::AwaitUsing => BindingKind::AwaitUsing,
        };
        for declarator in rt::values(declaration.declarations.begin_mut().__i, declaration.declarations.end_mut().__i) {
            self.enter(declarator.cast());
            self.visit_binding_pattern(declarator.target.cast(), kind, declarator.cast());
            self.visit_expression(declarator.init);
            self.note_name_inference(declarator.target.cast(), declarator.init);
        }
    }

    /// `x = function() {}`, `let x = class {}`, `[x = () => {}] = a`: the
    /// function's `name` property is taken from the binding.
    #[inline]
    pub unsafe fn is_anonymous_function_definition(e: Ptr<Expression>) -> bool {
        if e.is_null() {
            return false;
        }
        match e.kind {
            NodeKind::ArrowFunctionExpression => true,
            NodeKind::FunctionExpression => {
                rt::base_after!((*e).cast_mut::<FunctionExpression>(), Expression, FunctionData).name.is_null()
            }
            NodeKind::ClassExpression => {
                rt::base_after!((*e).cast_mut::<ClassExpression>(), Expression, ClassData).name.is_null()
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn note_name_inference(&self, target: Ptr<Node>, value: Ptr<Expression>) {
        if target.is_null() || !matches!(target.kind, NodeKind::Identifier) {
            return;
        }
        if !Self::is_anonymous_function_definition(value) {
            return;
        }
        self.names_function_ids.push_back_move((*target).cast_mut::<Identifier>());
    }

    /// Declares the identifiers of a binding pattern; default values and
    /// computed keys are expressions evaluated in the current scope.
    #[inline]
    pub unsafe fn visit_binding_pattern(&self, pattern: Ptr<Node>, kind: BindingKind, declaration: Ptr<Node>) {
        if pattern.is_null() {
            return;
        }
        self.enter(pattern);
        match pattern.kind {
            NodeKind::Identifier => {
                let scope: Ptr<Scope> =
                    if matches!(kind, BindingKind::Var) { self.current.var_scope_mut() } else { self.current };
                self.declare((*pattern).cast_mut::<Identifier>(), kind, declaration, scope);
            }
            NodeKind::ObjectPattern => {
                let range = (*pattern).cast_mut::<ObjectPattern>().properties.p();
                for property in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    self.enter(property);
                    let p = property.as_mut::<Property, { Property::KIND as u8 }>();
                    if !p.is_null() {
                        self.visit_property_key(p.key, p.computed);
                        self.visit_binding_pattern(p.value.cast(), kind, declaration);
                    } else {
                        self.visit_binding_pattern(property, kind, declaration);
                    }
                }
            }
            NodeKind::ArrayPattern => {
                let range = (*pattern).cast_mut::<ArrayPattern>().elements.p();
                for element in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    self.visit_binding_pattern(element.cast(), kind, declaration);
                }
            }
            NodeKind::AssignmentPattern => {
                let p = (*pattern).cast_mut::<AssignmentPattern>();
                self.visit_binding_pattern(p.left.cast(), kind, declaration);
                self.visit_expression(p.right);
                self.note_name_inference(p.left.cast(), p.right);
            }
            NodeKind::RestElement => {
                self.visit_binding_pattern((*pattern).cast_mut::<RestElement>().argument.cast(), kind, declaration);
            }
            _ => {
                // Not a pattern (e.g. a MemberExpression in a sloppy for-in head
                // that the parser let through): treat as an assignment target.
                self.visit_assignment_target((*pattern).cast_mut::<Expression>());
            }
        }
    }

    // --- expressions ---

    #[inline]
    pub unsafe fn visit_property_key(&self, key: Ptr<Expression>, computed: bool) {
        if key.is_null() {
            return;
        }
        if computed {
            self.visit_expression(key);
            return;
        }
        self.enter(key.cast());
        let id = key.as_mut::<Identifier, { Identifier::KIND as u8 }>();
        if !id.is_null() {
            self.note_name(id.name);
        }
        let id = key.as_mut::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>();
        if !id.is_null() {
            self.note_name(id.name);
        }
    }

    #[inline]
    pub unsafe fn visit_expressions(&self, expressions: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        for expression in rt::values(expressions.begin().__i, expressions.end().__i) {
            self.visit_expression(expression);
        }
    }

    /// An expression in assignment-target position: identifiers are writes,
    /// patterns bind nothing (they assign to existing targets).
    #[inline]
    pub unsafe fn visit_assignment_target(&self, target: Ptr<Expression>) {
        if target.is_null() {
            return;
        }
        self.enter(target.cast());
        match target.kind {
            NodeKind::Identifier => {
                self.reference((*target).cast_mut::<Identifier>(), /* is_write= */ true);
            }
            NodeKind::ObjectPattern => {
                let range = (*target).cast_mut::<ObjectPattern>().properties.p();
                for property in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    self.enter(property);
                    let p = property.as_mut::<Property, { Property::KIND as u8 }>();
                    if !p.is_null() {
                        self.visit_property_key(p.key, p.computed);
                        self.visit_assignment_target(p.value);
                    } else {
                        self.visit_assignment_target((*property).cast_mut::<Expression>());
                    }
                }
            }
            NodeKind::ArrayPattern => {
                let range = (*target).cast_mut::<ArrayPattern>().elements.p();
                for element in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    self.visit_assignment_target(element);
                }
            }
            NodeKind::AssignmentPattern => {
                let p = (*target).cast_mut::<AssignmentPattern>();
                self.visit_assignment_target(p.left);
                self.visit_expression(p.right);
                self.note_name_inference(p.left.cast(), p.right);
            }
            NodeKind::RestElement => {
                self.visit_assignment_target((*target).cast_mut::<RestElement>().argument);
            }
            _ => {
                self.visit_expression(target);
            }
        }
    }

    #[inline]
    pub unsafe fn visit_expression(&self, e: Ptr<Expression>) {
        if e.is_null() {
            return;
        }
        self.enter(e.cast());
        match e.kind {
            NodeKind::Identifier => {
                self.reference((*e).cast_mut::<Identifier>(), /* is_write= */ false);
            }
            NodeKind::PrivateIdentifier => {
                self.note_name((*e).cast_mut::<PrivateIdentifier>().name);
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
                self.visit_expressions((*e).cast_mut::<ArrayExpression>().elements.p());
            }
            NodeKind::ObjectExpression => {
                let range = (*e).cast_mut::<ObjectExpression>().properties.p();
                for property in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                    self.enter(property);
                    let p = property.as_mut::<Property, { Property::KIND as u8 }>();
                    if !p.is_null() {
                        self.visit_property_key(p.key, p.computed);
                        self.visit_expression(p.value);
                    } else {
                        self.visit_expression((*property).cast_mut::<Expression>());
                    }
                }
            }
            NodeKind::FunctionExpression => {
                self.visit_function(
                    {
                        let p_ = (*e).cast_mut::<FunctionExpression>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
                    },
                    e.cast(),
                    /* is_arrow= */ false,
                    /* is_expression= */ true,
                );
            }
            NodeKind::ArrowFunctionExpression => {
                self.visit_function(
                    {
                        let p_ = (*e).cast_mut::<ArrowFunctionExpression>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
                    },
                    e.cast(),
                    /* is_arrow= */ true,
                    /* is_expression= */ true,
                );
            }
            NodeKind::ClassExpression => {
                self.visit_class(
                    {
                        let p_ = (*e).cast_mut::<ClassExpression>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
                    },
                    e.cast(),
                    /* is_expression= */ true,
                );
            }
            NodeKind::UnaryExpression => {
                self.visit_expression((*e).cast_mut::<UnaryExpression>().argument);
            }
            NodeKind::UpdateExpression => {
                self.visit_assignment_target((*e).cast_mut::<UpdateExpression>().argument);
            }
            NodeKind::BinaryExpression => {
                let b = (*e).cast_mut::<BinaryExpression>();
                self.visit_expression(b.left);
                self.visit_expression(b.right);
            }
            NodeKind::LogicalExpression => {
                let l = (*e).cast_mut::<LogicalExpression>();
                self.visit_expression(l.left);
                self.visit_expression(l.right);
            }
            NodeKind::AssignmentExpression => {
                let a = (*e).cast_mut::<AssignmentExpression>();
                self.visit_assignment_target(a.left);
                self.visit_expression(a.right);
                if matches!(a.op, AssignOp::Assign | AssignOp::OrAssign | AssignOp::AndAssign | AssignOp::NullishAssign)
                {
                    self.note_name_inference(a.left.cast(), a.right);
                }
            }
            NodeKind::MemberExpression => {
                let m = (*e).cast_mut::<MemberExpression>();
                self.visit_expression(m.object);
                self.visit_property_key(m.property, m.computed);
            }
            NodeKind::ConditionalExpression => {
                let c = (*e).cast_mut::<ConditionalExpression>();
                self.visit_expression(c.test);
                self.visit_expression(c.consequent);
                self.visit_expression(c.alternate);
            }
            NodeKind::CallExpression => {
                let c = (*e).cast_mut::<CallExpression>();
                let callee = c.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !callee.is_null() {
                    if eq(callee.name, string_view::of(c"eval")) {
                        self.current.m().has_direct_eval = true;
                    }
                }
                self.visit_expression(c.callee);
                self.visit_expressions(c.arguments.p());
            }
            NodeKind::NewExpression => {
                let n = (*e).cast_mut::<NewExpression>();
                self.visit_expression(n.callee);
                self.visit_expressions(n.arguments.p());
            }
            NodeKind::SequenceExpression => {
                self.visit_expressions((*e).cast_mut::<SequenceExpression>().expressions.p());
            }
            NodeKind::YieldExpression => {
                self.visit_expression((*e).cast_mut::<YieldExpression>().argument);
            }
            NodeKind::AwaitExpression => {
                self.visit_expression((*e).cast_mut::<AwaitExpression>().argument);
            }
            NodeKind::TemplateLiteral => {
                let t = (*e).cast_mut::<TemplateLiteral>();
                for quasi in rt::values(t.quasis.begin_mut().__i, t.quasis.end_mut().__i) {
                    self.enter(quasi.cast());
                }
                self.visit_expressions(t.expressions.p());
            }
            NodeKind::TaggedTemplateExpression => {
                let t = (*e).cast_mut::<TaggedTemplateExpression>();
                self.visit_expression(t.tag);
                self.visit_expression(t.quasi.cast());
            }
            NodeKind::ImportExpression => {
                let i = (*e).cast_mut::<ImportExpression>();
                self.visit_expression(i.source);
                self.visit_expression(i.options);
            }
            NodeKind::ChainExpression => {
                self.visit_expression((*e).cast_mut::<ChainExpression>().expression);
            }
            NodeKind::SpreadElement => {
                self.visit_expression((*e).cast_mut::<SpreadElement>().argument);
            }
            NodeKind::NativeCallExpression => {
                self.visit_expressions((*e).cast_mut::<NativeCallExpression>().arguments.p());
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement => {
                // Patterns only occur in target positions; be robust anyway.
                self.visit_assignment_target(e);
            }
            _ => {
                redline_warn!(c"scope".p(), c"Unhandled expression kind %s".p(), node_kind_name(e.kind));
            }
        }
    }

    // --- functions and classes ---

    #[inline]
    pub unsafe fn has_simple_parameters(fn_: Ptr<FunctionData>) -> bool {
        let begin = fn_.params.begin();
        let end = fn_.params.end();
        while !eq_wrap_iter(begin, end) {
            let param = *begin.deref();
            if param.is_null() || !matches!(param.kind, NodeKind::Identifier) {
                return false;
            }
            begin.inc();
        }
        true
    }

    #[inline]
    pub unsafe fn visit_function(&self, fn_: Ptr<FunctionData>, node: Ptr<Node>, is_arrow: bool, is_expression: bool) {
        let scope = self.new_scope(if is_arrow { ScopeKind::Arrow } else { ScopeKind::Function }, node);
        scope.m().strict = scope.strict || fn_.strict;
        scope.m().is_async = fn_.is_async;
        scope.m().is_generator = fn_.is_generator;
        let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
        if is_expression && !fn_.name.is_null() {
            self.declare(fn_.name, BindingKind::FunctionName, node, scope);
            self.enter(fn_.name.base.base.p());
        }
        for param in rt::values(fn_.params.begin_mut().__i, fn_.params.end_mut().__i) {
            self.visit_binding_pattern(param.cast(), BindingKind::Parameter, node);
        }
        if fn_.body.is_null() {
            self.visit_expression(fn_.expression_body);
        } else if Self::has_simple_parameters(fn_) {
            self.visit_block_body(fn_.body);
        } else {
            // Parameter expressions (defaults, computed keys) must not see the
            // body's declarations: the body gets a var scope of its own.
            let body_scope = self.new_scope(ScopeKind::FunctionBody, fn_.body.base.base.p());
            let _body_guard = rt::scoped(ScopeGuard::new(self.p(), body_scope));
            for statement in rt::values(fn_.body.body.begin_mut().__i, fn_.body.body.end_mut().__i) {
                let declaration = statement.as_mut::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
                if !declaration.is_null() {
                    if !rt::base_after!(declaration, Statement, FunctionData).name.is_null() {
                        raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(&*raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<Ptr<Scope>, FlatHashSetStringView>>>::index_flat_hash_map_policy::<Ptr<Scope>, FlatHashSetStringView, Ptr<Scope>, RawHashSetIteratorScope>(&self.body_function_names, body_scope.p()), rt::base_after!(declaration, Statement, FunctionData).name.name);
                    }
                }
            }
            self.visit_statements(fn_.body.body.p());
        }
    }

    #[inline]
    pub unsafe fn visit_class(&self, cls: Ptr<ClassData>, node: Ptr<Node>, is_expression: bool) {
        let scope = self.new_scope(ScopeKind::Class, node);
        scope.m().strict = true;
        let _guard = rt::scoped(ScopeGuard::new(self.p(), scope));
        if is_expression && !cls.name.is_null() {
            self.declare(cls.name, BindingKind::ClassName, node, scope);
            self.enter(cls.name.base.base.p());
        }
        // The heritage is evaluated inside the class scope, where the class's
        // own name is in its temporal dead zone (`class x extends x {}`).
        self.visit_expression(cls.super_class);
        if cls.body.is_null() {
            return;
        }
        self.enter(cls.body.cast());
        for member in rt::values(cls.body.members.begin_mut().__i, cls.body.members.end_mut().__i) {
            self.enter(member);
            match member.kind {
                NodeKind::MethodDefinition => {
                    let m = (*member).cast_mut::<MethodDefinition>();
                    self.visit_property_key(m.key, m.computed);
                    if !m.value.is_null() {
                        self.visit_function(
                            if m.value.is_null() {
                                Ptr::null()
                            } else {
                                m.value.cast::<u8>().add(size_of::<Expression>()).cast()
                            },
                            m.value.cast(),
                            /* is_arrow= */ false,
                            /* is_expression= */ false,
                        );
                    }
                }
                NodeKind::PropertyDefinition => {
                    let p = (*member).cast_mut::<PropertyDefinition>();
                    self.visit_property_key(p.key, p.computed);
                    if !p.value.is_null() {
                        let init_scope = self.new_scope(ScopeKind::FieldInit, p.cast());
                        let _init_guard = rt::scoped(ScopeGuard::new(self.p(), init_scope));
                        self.visit_expression(p.value);
                    }
                }
                NodeKind::StaticBlock => {
                    let block = (*member).cast_mut::<StaticBlock>();
                    let block_scope = self.new_scope(ScopeKind::StaticBlock, block.cast());
                    let _block_guard = rt::scoped(ScopeGuard::new(self.p(), block_scope));
                    self.visit_statements(block.body.p());
                }
                _ => {}
            }
        }
    }

    // --- resolution ---

    #[inline]
    pub unsafe fn resolve(&self) {
        for reference in rt::each(self.pending.begin_mut().__i, self.pending.end_mut().__i) {
            let mut binding: Ptr<Binding> = Ptr::null();
            let mut dynamic = false;
            let mut s = reference.scope;
            while !s.is_null() {
                if matches!(s.kind, ScopeKind::With) || s.has_direct_eval {
                    dynamic = true;
                }
                let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
                    string_view,
                    map_slot_type<string_view, Ptr<Binding>>,
                    StringHash,
                >(&s.by_name, reference.identifier.name.p());
                if ne_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                        map_slot_type<string_view, Ptr<Binding>>,
                    >(&s.by_name)),
                ) {
                    binding = it.arrow().second;
                    break;
                }
                if eq(reference.identifier.name, string_view::of(c"arguments")) && matches!(s.kind, ScopeKind::Function)
                {
                    binding = self.implicit_arguments(s);
                    break;
                }
                s = s.parent;
            }
            if binding.is_null() {
                self.analysis.unresolved.push_back_copy(reference.identifier);
                continue;
            }
            self.analysis.set_binding_of(reference.identifier, binding);
            binding.references.push_back_copy(reference.identifier);
            if reference.is_write {
                binding.m().assigned = true;
            }
            if dynamic {
                binding.m().has_dynamic_reference = true;
            }
        }
    }

    #[inline]
    pub unsafe fn implicit_arguments(&self, scope: Ptr<Scope>) -> Ptr<Binding> {
        let binding = self.analysis.new_binding();
        binding.m().name = string_view::of(c"arguments");
        binding.m().kind = BindingKind::Implicit;
        binding.m().scope = scope;
        scope.bindings.push_back_copy(binding);
        *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>>>::index_flat_hash_map_policy::<
            string_view,
            Ptr<Binding>,
            string_view,
            RawHashSetIteratorStringView,
        >(&scope.by_name, binding.name.p())
        .m() = binding;
        binding
    }

    /// Annex B.3.3, second half: whether a block-level function is hoisted
    /// depends on the lexical bindings of the same name between the block and
    /// the function scope, and the hoisted `var` merges with any var-scoped
    /// binding of that name. Pin all of them.
    #[inline]
    pub unsafe fn pin_annex_b_functions(&self) {
        for fn_ in rt::each(self.annex_b_functions.begin_mut().__i, self.annex_b_functions.end_mut().__i) {
            for binding in rt::values(self.analysis.bindings.begin_mut().__i, self.analysis.bindings.end_mut().__i) {
                if !eq(binding.name, fn_.name) {
                    continue;
                }
                let mut s = binding.scope;
                while !s.is_null() {
                    if s == fn_.var_scope {
                        binding.m().pinned = true;
                        break;
                    }
                    s = s.parent;
                }
            }
        }
    }

    /// Nodes the explicit visitor did not touch (holes, template elements,
    /// ...) inherit the scope of their parent.
    #[inline]
    pub unsafe fn fill_missing_scopes(&self, root: Ptr<Node>) {
        walk(root, move |node: Ptr<Node>| -> bool {
            let mut scope = self.analysis.scope_of(node);
            if scope.is_null() {
                scope = self.current;
            }
            for_each_child(node, move |child: Ptr<Node>| {
                self.analysis.set_scope_if_unset(child, scope);
            });
            true
        });
    }

    #[inline]
    pub unsafe fn propagate_dynamic(scope: Ptr<Scope>) -> bool {
        let mut dynamic = matches!(scope.kind, ScopeKind::With) || scope.has_direct_eval;
        for child in rt::values(scope.children.begin_mut().__i, scope.children.end_mut().__i) {
            if Self::propagate_dynamic(child) {
                dynamic = true;
            }
        }
        scope.m().dynamic_inside = dynamic;
        dynamic
    }
}

impl rt::Destroy for ScopeBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut ScopeBuilder) { ScopeBuilder::destroy(&*this) }
}

impl ScopeAnalysis {
    // ---------------------------------------------------------------------------

    pub unsafe fn construct(&self) {
        self.m().root = Ptr::null();
        self.m().scope_storage = deque::<Scope>::new();
        self.m().binding_storage = deque::<Binding>::new();
        self.m().scopes = vector::<Ptr<Scope>, allocator<Ptr<Scope>>>::new();
        self.m().bindings = vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::new();
        self.m().scope_of = vector::<Ptr<Scope>, allocator<Ptr<Scope>>>::new();
        self.m().binding_of = vector::<Ptr<Binding>, allocator<Ptr<Binding>>>::new();
        self.m().id_flags = vector::<u8, allocator<u8>>::new();
        self.m().unresolved = vector::<Ptr<Identifier>, allocator<Ptr<Identifier>>>::new();
        self.m().all_names = FlatHashSetStringView::new_2();
    }

    pub unsafe fn destroy(&self) {
        self.all_names.destroy();
        self.unresolved.destroy();
        self.id_flags.destroy();
        self.binding_of.destroy();
        self.scope_of.destroy();
        self.bindings.destroy();
        self.scopes.destroy();
        self.binding_storage.destroy_2::<4, 4>();
        self.scope_storage.destroy_2::<4, 4>();
    }

    /// Analyzes the whole tree.
    pub unsafe fn analyze(tree: Ptr<Tree>) -> unique_ptr<Self, default_delete<Self>> {
        let mut analysis = make_unique_scope_analysis();
        let _analysis = rt::guard(analysis.p());
        let ids = tree.id_limit() as usize;
        analysis.scope_of.assign_usize(ids, Ptr::to(&mut Ptr::null()));
        analysis.binding_of.assign_usize(ids, Ptr::to(&mut Ptr::null()));
        analysis.id_flags.assign_usize(ids, Ptr::to(&mut 0));
        rt::scoped!(ScopeBuilder, builder = ScopeBuilder::new(analysis.get()));
        builder.build(tree);
        core::mem::forget(_analysis);
        analysis
    }

    /// overwrites
    /// The tables are sized for the tree at Analyze() time; a node with a larger
    /// id was created afterwards (not a legal input, but keep the lookups total).
    pub unsafe fn set_scope_of(&self, node: Ptr<Node>, scope: Ptr<Scope>) {
        if node.id as usize >= self.scope_of.size() {
            self.scope_of.resize_with_value(node.id.wrapping_add(1) as usize, Ptr::to(&mut Ptr::null()));
        }
        *self.scope_of.index_mut(node.id as usize).m() = scope;
    }

    pub unsafe fn set_scope_if_unset(&self, node: Ptr<Node>, scope: Ptr<Scope>) {
        if self.scope_of(node).is_null() {
            self.set_scope_of(node, scope);
        }
    }

    pub unsafe fn set_binding_of(&self, identifier: Ptr<Identifier>, binding: Ptr<Binding>) {
        if identifier.id as usize >= self.binding_of.size() {
            self.binding_of.resize_with_value(identifier.id.wrapping_add(1) as usize, Ptr::to(&mut Ptr::null()));
        }
        *self.binding_of.index_mut(identifier.id as usize).m() = binding;
    }

    pub unsafe fn add_flag(&self, identifier: Ptr<Identifier>, flag: IdFlag) {
        if identifier.id as usize >= self.id_flags.size() {
            self.id_flags.resize_with_value(identifier.id.wrapping_add(1) as usize, Ptr::to(&mut 0));
        }
        *self.id_flags.index_mut(identifier.id as usize).m() = *self.id_flags.index_mut(identifier.id as usize) | flag;
    }

    pub unsafe fn has_flag(&self, identifier: Ptr<Identifier>, flag: IdFlag) -> bool {
        (identifier.id as usize) < self.id_flags.size() && (*self.id_flags.index(identifier.id as usize) & flag) != 0
    }

    pub unsafe fn new_scope(&self) -> Ptr<Scope> {
        self.scopes.push_back_move(self.scope_storage.emplace_back::<4>());
        *self.scopes.back_mut()
    }

    pub unsafe fn new_binding(&self) -> Ptr<Binding> {
        self.bindings.push_back_move(self.binding_storage.emplace_back::<4>());
        *self.bindings.back_mut()
    }

    /// The innermost scope that contains `node` (for scope-introducing nodes:
    /// the scope they introduce). nullptr for nodes not in the analyzed tree.
    pub unsafe fn scope_of(&self, node: Ptr<Node>) -> Ptr<Scope> {
        if (node.id as usize) < self.scope_of.size() { *self.scope_of.index(node.id as usize) } else { Ptr::null() }
    }

    /// The binding a reference resolves to, or nullptr for globals and for
    /// identifiers that are not references (property names, labels, ...).
    pub unsafe fn binding_of(&self, identifier: Ptr<Identifier>) -> Ptr<Binding> {
        if (identifier.id as usize) < self.binding_of.size() {
            *self.binding_of.index(identifier.id as usize)
        } else {
            Ptr::null()
        }
    }

    /// True if `identifier` is a variable reference (as opposed to a property
    /// name, label or binding identifier).
    pub unsafe fn is_reference(&self, identifier: Ptr<Identifier>) -> bool {
        self.has_flag(identifier, id_flag::IS_REFERENCE)
    }

    /// True if `identifier` declares a binding.
    pub unsafe fn is_declaration(&self, identifier: Ptr<Identifier>) -> bool {
        self.has_flag(identifier, id_flag::IS_DECLARATION)
    }

    pub unsafe fn collect_visible(
        &self,
        ret: Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>>,
        scope: Ptr<Scope>,
        position: i32,
        initialized_only: bool,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetStringView, seen = FlatHashSetStringView::new_2());
        let mut s = scope;
        while !s.is_null() {
            for binding in rt::values(s.bindings.begin_mut().__i, s.bindings.end_mut().__i) {
                if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(&seen, binding.name.p()) != 0 {
                    continue;
                }
                // Hidden inner names (shadowed function expression names).
                let it = raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::find_mut::<
                    string_view,
                    map_slot_type<string_view, Ptr<Binding>>,
                    StringHash,
                >(&s.by_name, binding.name.p());
                if eq_2(
                    it.p(),
                    Ptr::to(&mut raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::end_mut::<
                        map_slot_type<string_view, Ptr<Binding>>,
                    >(&s.by_name)),
                ) || it.arrow().second != binding
                {
                    continue;
                }
                if initialized_only
                    && binding.is_lexical()
                    && !binding.identifier.is_null()
                    && position >= 0
                    && binding.identifier.start > position
                {
                    raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                        &seen,
                        binding.name,
                    ); // shadows outer ones all the same (TDZ)
                    continue;
                }
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &seen,
                    binding.name,
                );
                ret.push_back_copy(binding);
            }
            s = s.parent;
        }
        core::mem::forget(_result);
    }
}

/// True if evaluation of code in `inner` is deferred relative to `outer`
/// (a function boundary lies between them), so that a `let` whose
/// initializer contains the code may already be initialized when it runs.
pub unsafe fn crosses_function(inner: Ptr<Scope>, outer: Ptr<Scope>) -> bool {
    let mut s = inner;
    while !s.is_null() && s != outer {
        if matches!(s.kind, ScopeKind::Function | ScopeKind::Arrow | ScopeKind::FunctionBody) {
            return true;
        }
        s = s.parent;
    }
    false
}

impl ScopeAnalysis {
    /// All bindings visible to an expression at `node` (i.e. to code replacing
    /// it), innermost first; shadowed bindings are omitted. For
    /// scope-introducing nodes (functions, classes, blocks, loops with lexical
    /// declarations, ...) this is the enclosing scope: code replacing a function
    /// expression does not see its parameters. With `initialized_only`, lexical
    /// bindings declared textually after `node` are omitted, as are `let`/`const`
    /// bindings whose own initializer contains `node` (TDZ approximation).
    pub unsafe fn visible_at(
        &self,
        ret: Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>>,
        node: Ptr<Node>,
        initialized_only: bool,
    ) {
        let mut scope = self.scope_of(node);
        // A node that introduces a scope is itself evaluated in the enclosing one.
        if !scope.is_null() && scope.node == node && !scope.parent.is_null() {
            scope = scope.parent;
        }
        self.collect_visible(ret, scope, node.start, initialized_only);
        let _result = rt::guard(ret);
        if !initialized_only || node.start < 0 {
            core::mem::forget(_result);
            return;
        }
        // `let x = ...node...`: x is in its TDZ while the initializer runs, unless
        // the node sits in a nested function that runs later.
        ret.erase_wrap_iter(
            __wrap_iter::from_ptr(remove_if(ret.begin_mut(), ret.end_mut(), move |binding: Ptr<Binding>| -> bool {
                if !binding.is_lexical() || binding.declaration.is_null() {
                    return false;
                }
                let declaration = binding.declaration;
                if !declaration.is::<{ VariableDeclarator::KIND as u8 }>() {
                    return false;
                }
                if declaration.start < 0 || declaration.start > node.start || node.end > declaration.end {
                    return false;
                }
                !crosses_function(scope, binding.scope)
            })),
            __wrap_iter::from_ptr(ret.end_mut()),
        );
        core::mem::forget(_result);
    }

    /// All bindings visible to a statement inserted into the statement list of
    /// `owner` (Program, BlockStatement, SwitchCase, StaticBlock) at text
    /// position `position` (the end of the preceding statement, or the owner's
    /// start for the first slot): the scope `owner` holds its statements in plus
    /// the enclosing scopes. With `initialized_only`, lexical bindings declared
    /// after `position` are omitted (TDZ approximation).
    pub unsafe fn visible_in(
        &self,
        ret: Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>>,
        owner: Ptr<Node>,
        position: i32,
        initialized_only: bool,
    ) {
        self.collect_visible(ret, self.scope_of(owner), position, initialized_only);
    }

    /// True if no binding named `name` is visible at `node` and no reference
    /// to `name` resolves through `node`'s scope chain, i.e. introducing a
    /// declaration of `name` at `node` cannot change the meaning of existing
    /// code.
    pub unsafe fn is_name_free_at(&self, node: Ptr<Node>, name: string_view) -> bool {
        let scope = self.scope_of(node);
        if scope.is_null() {
            return raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count_string_view(&self.all_names, name.p()) == 0;
        }
        if !scope.lookup(name).is_null() {
            return false;
        }
        // Any reference to `name` from inside this scope would be captured.
        let begin = self.unresolved.begin();
        let end = self.unresolved.end();
        while !eq_wrap_iter(begin, end) {
            'next: {
                let reference = *begin.deref();
                if !eq(reference.name, name) {
                    break 'next;
                }
                let mut s = self.scope_of(reference.base.base.p());
                while !s.is_null() {
                    if s == scope {
                        return false;
                    }
                    s = s.parent;
                }
            }
            begin.inc();
        }
        let begin_2 = self.bindings.begin();
        let end_2 = self.bindings.end();
        while !eq_wrap_iter(begin_2, end_2) {
            'next: {
                let binding = *begin_2.deref();
                if !eq(binding.name, name) {
                    break 'next;
                }
                for reference in rt::values(binding.references.begin().__i, binding.references.end().__i) {
                    let mut s = self.scope_of(reference.base.base.p());
                    while !s.is_null() {
                        if s == scope {
                            return false;
                        }
                        s = s.parent;
                    }
                }
            }
            begin_2.inc();
        }
        true
    }

    /// A name of the form `<prefix><n>` that occurs nowhere in the program.
    pub unsafe fn fresh_name(&self, ret: Ptr<string>, prefix: string_view) {
        let mut i: i32 = 0;
        loop {
            {
                {
                    rt::scoped!(string, t = string::with_string_view(prefix, rt::zeroed!(allocator<i8>)));
                    rt::temp!(t_2, string);
                    add_string_string(ret, t.p(), {
                        to_string(t_2.p().raw(), i);
                        t_2.live()
                    });
                }
                let _candidate = rt::guard(ret);
                if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count(&self.all_names, ret) == 0 {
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
pub unsafe fn rename_binding(tree: Ptr<Tree>, binding: Ptr<Binding>, new_name: string_view) {
    let interned = tree.intern(new_name);
    raw_hash_set_2::<FlatHashMapPolicy<string_view, Ptr<Binding>>>::erase::<
        string_view,
        map_slot_type<string_view, Ptr<Binding>>,
        StringHash,
    >(&binding.scope.by_name, binding.name.p());
    binding.m().name = interned;
    *raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<string_view, Ptr<Binding>>>>::index_flat_hash_map_policy::<
        string_view,
        Ptr<Binding>,
        string_view,
        RawHashSetIteratorStringView,
    >(&binding.scope.by_name, interned.p())
    .m() = binding;
    for identifier in rt::values(binding.declarations.begin_mut().__i, binding.declarations.end_mut().__i) {
        identifier.m().name = interned;
    }
    for identifier in rt::values(binding.references.begin_mut().__i, binding.references.end_mut().__i) {
        identifier.m().name = interned;
    }
}

/// Renames every binding that is safe to rename to `<prefix><n>`. Returns
/// the number of renamed bindings. Used as a behavioural self-test of the
/// scope analysis: the renamed program must behave like the original.
pub unsafe fn rename_all_bindings(
    tree: Ptr<Tree>,
    analysis: Ptr<ScopeAnalysis>,
    prefix: string_view,
    which: RenameScope,
) -> usize {
    let mut renamed: usize = 0;
    let mut counter: i32 = 0;
    let range = analysis.bindings();
    for binding in rt::values(range.begin().__i, range.end().__i) {
        if !binding.safe_to_rename() {
            continue;
        }
        let is_function_like = matches!(
            binding.kind,
            BindingKind::Function | BindingKind::Class | BindingKind::FunctionName | BindingKind::ClassName
        ) || binding.names_function;
        if matches!(which, RenameScope::Variables) && is_function_like {
            continue;
        }
        rt::scoped!(string, candidate = string::new());
        loop {
            {
                rt::scoped!(string, t = string::with_string_view(prefix, rt::zeroed!(allocator<i8>)));
                rt::temp!(t_2, string);
                rt::object!(
                    string,
                    t_3 = add_string_string(t.p(), {
                        to_string(t_2.p().raw(), counter);
                        t_2.live()
                    })
                );
                candidate.assign_move(t_3);
            }
            counter = counter.wrapping_add(1);
            if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::count(&*analysis.all_names(), candidate.p()) == 0 {
                break;
            }
        }
        rename_binding(tree, binding, candidate.to_basic_string_view());
        renamed = renamed.wrapping_add(1);
    }
    renamed
}

impl ScopeAnalysis {
    /// Human-readable dump (used by `redline parse --scopes`).
    pub unsafe fn dump(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        rt::local!(dump, function_5<*const __policy_storage, *const Scope, i32>);
        *dump.m() = rt::function!(move |scope: Ptr<Scope>, indent: i32| {
            ret.append_usize((indent as usize).wrapping_mul(2), b' ' as i8);
            {
                rt::object!(
                    string,
                    t = string_printf(
                        c"%s scope n%u (%s)%s%s%s%s\n".p(),
                        rt::va!(
                            scope_kind_name(scope.kind),
                            scope.node.id,
                            node_kind_name(scope.node.kind),
                            if scope.strict { c" strict".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            if scope.is_async { c" async".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            if scope.is_generator { c" generator".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                            if scope.has_direct_eval { c" direct-eval".p() } else { Ptr::new(rt::EMPTY.as_ptr()) }
                        )
                    )
                );
                ret.add_assign(t);
            }
            let begin = scope.bindings.begin();
            let end = scope.bindings.end();
            while !eq_wrap_iter(begin, end) {
                let binding = *begin.deref();
                ret.append_usize((indent as usize).wrapping_mul(2).wrapping_add(2), b' ' as i8);
                {
                    rt::object!(
                        string,
                        t = string_printf(
                            c"%s %.*s".p(),
                            rt::va!(binding_kind_name(binding.kind), binding.name.size() as i32, binding.name.data())
                        )
                    );
                    ret.add_assign(t);
                }
                if !binding.identifier.is_null() {
                    rt::object!(string, t = string_printf(c" (n%u)".p(), rt::va!(binding.identifier.id)));
                    ret.add_assign(t);
                }
                {
                    rt::object!(
                        string,
                        t = string_printf(
                            c": %zu refs%s%s%s".p(),
                            rt::va!(
                                binding.references.size(),
                                if binding.assigned { c", assigned".p() } else { Ptr::new(rt::EMPTY.as_ptr()) },
                                if binding.names_function {
                                    c", names-function".p()
                                } else {
                                    Ptr::new(rt::EMPTY.as_ptr())
                                },
                                if binding.safe_to_rename() { Ptr::new(rt::EMPTY.as_ptr()) } else { c", pinned".p() }
                            )
                        )
                    );
                    ret.add_assign(t);
                }
                if !binding.references.empty() {
                    ret.add_assign_2(c" [".p());
                    let mut i: usize = 0;
                    while i < binding.references.size() && i < 8 {
                        {
                            if i > 0 {
                                ret.add_assign_i8(b' ' as i8);
                            }
                            rt::object!(
                                string,
                                t = string_printf(c"n%u".p(), rt::va!((*binding.references.index(i)).id))
                            );
                            ret.add_assign(t);
                        }
                        i += 1;
                    }
                    if binding.references.size() > 8 {
                        ret.add_assign_2(c" ...".p());
                    }
                    ret.add_assign_i8(b']' as i8);
                }
                ret.add_assign_i8(b'\n' as i8);
                begin.inc();
            }
            let begin_2 = scope.children.begin();
            let end_2 = scope.children.end();
            while !eq_wrap_iter(begin_2, end_2) {
                let child = *begin_2.deref();
                dump.call(child, indent.wrapping_add(1));
                begin_2.inc();
            }
        });
        let _dump = rt::guard(dump);
        if !self.root.is_null() {
            dump.call(self.root, 0);
        }
        if !self.unresolved.empty() {
            rt::scoped!(FlatHashSetStringView, names = FlatHashSetStringView::new_2());
            ret.add_assign_2(c"globals:".p());
            let begin = self.unresolved.begin();
            let end = self.unresolved.end();
            while !eq_wrap_iter(begin, end) {
                let id = *begin.deref();
                if raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &names, id.name,
                )
                .second
                {
                    rt::object!(
                        string,
                        t = string_printf(c" %.*s".p(), rt::va!(id.name.size() as i32, id.name.data()))
                    );
                    ret.add_assign(t);
                }
                begin.inc();
            }
            ret.add_assign_i8(b'\n' as i8);
        }
        core::mem::forget(_out);
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc, experimental/redline/core/builder.h

use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::ast_builder::anchor;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::known_keys::derive_known_keys;
#[cfg(feature = "redline")]
use crate::experimental::redline::core_::random::Random;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, BinaryExpression, BinaryOp, BlockStatement,
    CallExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, ConditionalExpression, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, FunctionData, FunctionDeclaration, FunctionExpression,
    Identifier, LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition, MethodKind, NewExpression,
    Node, NodeKind, ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    SequenceExpression, SpreadElement, Statement, StaticBlock, SwitchCase, TaggedTemplateExpression, UnaryExpression,
    UnaryOp, VariableDeclarator, as_class_data_mut, as_function_data_mut, for_each_child, walk,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, BindingKind, ScopeAnalysis};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::unordered_map::UnorderedMapBindingInfo;
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetBinding, FlatHashSetStringView};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::find_if_wrap_iter_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, sub_wrap_iter};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map::UnorderedMapI32String;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::vector;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::string::add_copy_string;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::FlatHashSetPolicy;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator_2, raw_hash_set_2, raw_hash_set_const_iterator,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::libc__::src::src::string::to_string;

/// Coarse value types used to pick plausible operands and methods. This is
/// not a type system; it is a guess derived from declarations.
pub type JsType = u8;
pub mod js_type {
    pub const UNKNOWN: u8 = 0;
    pub const NUMBER: u8 = 1;
    pub const STRING: u8 = 2;
    pub const BOOLEAN: u8 = 3;
    pub const BIGINT: u8 = 4;
    pub const SYMBOL: u8 = 5;
    pub const NULLISH: u8 = 6;
    pub const ARRAY: u8 = 7;
    pub const OBJECT: u8 = 8;
    pub const FUNCTION: u8 = 9;
    pub const CLASS: u8 = 10;
    pub const REGEXP: u8 = 11;
    pub const MAP: u8 = 12;
    pub const SET: u8 = 13;
    pub const PROMISE: u8 = 14;
    pub const TYPED_ARRAY: u8 = 15;
    pub const ARRAY_BUFFER: u8 = 16;
    pub const DATE: u8 = 17;
    pub const ERROR: u8 = 18;
    /// Builtin object types of the typed model (core/environment_typed.cc).
    pub const DATA_VIEW: u8 = 19;
    pub const SHARED_ARRAY_BUFFER: u8 = 20;
    pub const WEAK_MAP: u8 = 21;
    pub const WEAK_SET: u8 = 22;
    pub const WEAK_REF: u8 = 23;
    pub const FINALIZATION_REGISTRY: u8 = 24;
    /// iterator helpers: map, filter, take, toArray, ...
    pub const ITERATOR: u8 = 25;
    pub const DISPOSABLE_STACK: u8 = 26;
    pub const ASYNC_DISPOSABLE_STACK: u8 = 27;
    pub const TEMPORAL_INSTANT: u8 = 28;
    pub const TEMPORAL_DURATION: u8 = 29;
    pub const TEMPORAL_PLAIN_DATE: u8 = 30;
    pub const TEMPORAL_PLAIN_TIME: u8 = 31;
    pub const TEMPORAL_PLAIN_DATE_TIME: u8 = 32;
    pub const TEMPORAL_PLAIN_YEAR_MONTH: u8 = 33;
    pub const TEMPORAL_PLAIN_MONTH_DAY: u8 = 34;
    pub const TEMPORAL_ZONED_DATE_TIME: u8 = 35;
    pub const INTL_LOCALE: u8 = 36;
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub name: string_view,
    pub type_: JsType,
    /// nullptr for globals/builtins
    pub binding: Ptr<Binding>,
    pub is_constant: bool,
}

#[cfg(feature = "redline")]
impl Variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: string_view::new(), type_: js_type::UNKNOWN, binding: Ptr::null(), is_constant: false }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().name = other.name;
        self.m().type_ = other.type_;
        self.m().binding = other.binding;
        self.m().is_constant = other.is_constant;
        self.p()
    }
}

/// A property key that a value has, with what is known about its value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownKey {
    pub name: string_view,
    pub type_: JsType,
    /// The number of parameters of a method, or -1 for a data property.
    pub arity: i32,
    /// For a class: true for a key of its instances, false for a static key.
    pub on_instance: bool,
}

/// Facts about the value of a variable that its JsType guess does not give.
/// Generators record them for the variables that they declare. For older
/// variables, Builder::info_of() derives them from the tree. Missing data is
/// normal: each field can be empty.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingInfo {
    /// The types of the parameters of a function or of a class constructor,
    /// in order.
    pub parameters: vector<u8, allocator<u8>>,
    /// Property keys that the value has.
    pub keys: vector<KnownKey, allocator<KnownKey>>,
}

#[cfg(feature = "redline")]
impl BindingInfo {
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: vector::new(), keys: vector::new() } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { parameters: vector::new_move(other.parameters.p()), keys: vector::new_move(other.keys.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.keys.destroy();
        self.parameters.destroy();
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for BindingInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingInfo) { BindingInfo::destroy(&*this) }
}

/// What a mutator may do at a node.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpressionRole {
    /// an ordinary expression: may be replaced by any expression
    Value,
    /// assignment target: may only be replaced by another target
    Target,
    /// declaration name, property key, label, pattern part, ...
    NotReplaceable,
}

/// A private name `#name` that an enclosing class declares, and what code can
/// do with it without an error.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateName {
    /// without the '#'
    pub name: string_view,
    pub is_static: bool,
    /// a field, a method or a getter
    pub readable: bool,
    /// a field or a setter
    pub writable: bool,
    /// a method
    pub callable: bool,
    /// Declared by a class around the innermost class: `this` is never an
    /// instance of that class.
    pub outer: bool,
}

impl PrivateName {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::new(),
            is_static: false,
            readable: true,
            writable: true,
            callable: false,
            outer: false,
        }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().name = other.name;
        self.m().is_static = other.is_static;
        self.m().readable = other.readable;
        self.m().writable = other.writable;
        self.m().callable = other.callable;
        self.m().outer = other.outer;
        self.p()
    }
}

/// A mutable program under construction: a FAST tree plus the analyses and
/// editing primitives mutators and generators need. Analyses are recomputed
/// lazily after structural edits (invalidate()).
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder {
    pub tree: Ptr<Tree>,
    pub rng: Ptr<Random>,
    pub scopes: unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>,
    /// Parent of each node, indexed by Node::id (nullptr for the root and for
    /// nodes created after the map was built).
    pub parents: vector<Ptr<Node>, allocator<Ptr<Node>>>,
    pub parents_valid: bool,
    /// Names fresh_name() must avoid; all views are interned in tree.
    pub used_names: FlatHashSetStringView,
    pub used_names_valid: bool,
    pub name_counters: UnorderedMapI32String,
    /// Facts about variables (record_info, info_of). The keys are interned in
    /// tree. A node map keeps the values at their addresses when the map
    /// grows.
    pub binding_info: UnorderedMapBindingInfo,
}

// --- statement lists ------------------------------------------------------

/// A position in a statement list: `index` may equal list->size() for an
/// insertion at the end.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderSlot {
    pub list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    pub index: usize,
    /// Program, BlockStatement, SwitchCase, StaticBlock
    pub owner: Ptr<Node>,
}

#[cfg(feature = "redline")]
impl BuilderSlot {
    #[inline]
    pub unsafe fn valid(&self) -> bool { !self.list.is_null() }

    #[inline]
    pub unsafe fn statement(&self) -> Ptr<Statement> {
        if self.index < self.list.size() { *self.list.index_mut(self.index) } else { Ptr::null() }
    }
}

// --- member lists ---------------------------------------------------------

/// A position in the member list of a class body or in the property list
/// of an object literal. `index` may equal the list size for an insertion
/// at the end.
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberSlot {
    /// ClassBody or ObjectExpression
    pub owner: Ptr<Node>,
    pub index: usize,
}

// --- syntactic context ----------------------------------------------------

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderContext {
    pub strict: bool,
    /// `return` allowed
    pub in_function: bool,
    /// `await` allowed
    pub in_async: bool,
    /// `yield` allowed
    pub in_generator: bool,
    /// `continue` allowed (`break` too)
    pub in_loop: bool,
    /// `break` allowed
    pub in_switch: bool,
    /// `super.x` allowed
    pub in_method: bool,
    /// `super()` allowed (if derived)
    pub in_constructor: bool,
    pub has_super_class: bool,
    pub in_static_block: bool,
    pub in_class_field: bool,
    /// `this` meaningful (always syntactically ok)
    pub has_this: bool,
    /// inside a non-arrow function
    pub has_arguments: bool,
    /// enclosing labels
    pub labels: vector<string_view, allocator<string_view>>,
    /// The enclosing labels that name a loop: `continue L` needs one.
    pub loop_labels: vector<string_view, allocator<string_view>>,
    /// In a static method, static field initializer or static block: `this`
    /// is the class.
    pub static_member: bool,
    /// In a method, field initializer or static block of a class, not of an
    /// object literal: `this` is an instance or (static_member) the class.
    pub class_this: bool,
    /// The private names of the enclosing classes, innermost first.
    pub private_names: vector<PrivateName, allocator<PrivateName>>,
}

#[cfg(feature = "redline")]
impl BuilderContext {
    #[inline]
    pub unsafe fn break_allowed(&self) -> bool { self.in_loop || self.in_switch }
}

#[cfg(feature = "redline")]
impl rt::Destroy for BuilderContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuilderContext) { BuilderContext::destroy(&*this) }
}

#[cfg(feature = "redline")]
impl Builder {
    #[inline]
    pub unsafe fn tree(&self) -> Ptr<Tree> { self.tree }

    #[inline]
    pub unsafe fn rng(&self) -> Ptr<Random> { self.rng }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<Program> { self.tree.root() }
}

#[cfg(feature = "redline")]
impl BuilderSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { list: Ptr::null(), index: 0, owner: Ptr::null() } }
}

#[cfg(feature = "redline")]
impl BuilderContext {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            strict: false,
            in_function: false,
            in_async: false,
            in_generator: false,
            in_loop: false,
            in_switch: false,
            in_method: false,
            in_constructor: false,
            has_super_class: false,
            in_static_block: false,
            in_class_field: false,
            has_this: true,
            has_arguments: false,
            labels: vector::new(),
            loop_labels: vector::new(),
            static_member: false,
            class_this: false,
            private_names: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            strict: other.strict,
            in_function: other.in_function,
            in_async: other.in_async,
            in_generator: other.in_generator,
            in_loop: other.in_loop,
            in_switch: other.in_switch,
            in_method: other.in_method,
            in_constructor: other.in_constructor,
            has_super_class: other.has_super_class,
            in_static_block: other.in_static_block,
            in_class_field: other.in_class_field,
            has_this: other.has_this,
            has_arguments: other.has_arguments,
            labels: vector::new_move(other.labels.p()),
            loop_labels: vector::new_move(other.loop_labels.p()),
            static_member: other.static_member,
            class_this: other.class_this,
            private_names: vector::new_move(other.private_names.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            strict: other.strict,
            in_function: other.in_function,
            in_async: other.in_async,
            in_generator: other.in_generator,
            in_loop: other.in_loop,
            in_switch: other.in_switch,
            in_method: other.in_method,
            in_constructor: other.in_constructor,
            has_super_class: other.has_super_class,
            in_static_block: other.in_static_block,
            in_class_field: other.in_class_field,
            has_this: other.has_this,
            has_arguments: other.has_arguments,
            labels: vector::new_copy(other.labels.p()),
            loop_labels: vector::new_copy(other.loop_labels.p()),
            static_member: other.static_member,
            class_this: other.class_this,
            private_names: vector::new_copy_vector_2::<21>(other.private_names.p()),
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().strict = other.strict;
        self.m().in_function = other.in_function;
        self.m().in_async = other.in_async;
        self.m().in_generator = other.in_generator;
        self.m().in_loop = other.in_loop;
        self.m().in_switch = other.in_switch;
        self.m().in_method = other.in_method;
        self.m().in_constructor = other.in_constructor;
        self.m().has_super_class = other.has_super_class;
        self.m().in_static_block = other.in_static_block;
        self.m().in_class_field = other.in_class_field;
        self.m().has_this = other.has_this;
        self.m().has_arguments = other.has_arguments;
        self.labels.assign_value(other.labels.p());
        self.loop_labels.assign_value(other.loop_labels.p());
        self.m().static_member = other.static_member;
        self.m().class_this = other.class_this;
        self.private_names.assign_value_vector_4::<21>(other.private_names.p());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().strict = other.strict;
        self.m().in_function = other.in_function;
        self.m().in_async = other.in_async;
        self.m().in_generator = other.in_generator;
        self.m().in_loop = other.in_loop;
        self.m().in_switch = other.in_switch;
        self.m().in_method = other.in_method;
        self.m().in_constructor = other.in_constructor;
        self.m().has_super_class = other.has_super_class;
        self.m().in_static_block = other.in_static_block;
        self.m().in_class_field = other.in_class_field;
        self.m().has_this = other.has_this;
        self.m().has_arguments = other.has_arguments;
        self.labels.assign_move(other.labels.p());
        self.loop_labels.assign_move(other.loop_labels.p());
        self.m().static_member = other.static_member;
        self.m().class_this = other.class_this;
        self.private_names.assign_move(other.private_names.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.private_names.destroy();
        self.loop_labels.destroy();
        self.labels.destroy();
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Builder) { Builder::destroy(&*this) }
}

pub unsafe fn js_type_name(type_: JsType) -> Ptr<i8> {
    match type_ {
        js_type::UNKNOWN => return c"unknown".p(),
        js_type::NUMBER => return c"number".p(),
        js_type::STRING => return c"string".p(),
        js_type::BOOLEAN => return c"boolean".p(),
        js_type::BIGINT => return c"bigint".p(),
        js_type::SYMBOL => return c"symbol".p(),
        js_type::NULLISH => return c"nullish".p(),
        js_type::ARRAY => return c"array".p(),
        js_type::OBJECT => return c"object".p(),
        js_type::FUNCTION => return c"function".p(),
        js_type::CLASS => return c"class".p(),
        js_type::REGEXP => return c"regexp".p(),
        js_type::MAP => return c"map".p(),
        js_type::SET => return c"set".p(),
        js_type::PROMISE => return c"promise".p(),
        js_type::TYPED_ARRAY => return c"typedarray".p(),
        js_type::ARRAY_BUFFER => return c"arraybuffer".p(),
        js_type::DATE => return c"date".p(),
        js_type::ERROR => return c"error".p(),
        js_type::DATA_VIEW => return c"dataview".p(),
        js_type::SHARED_ARRAY_BUFFER => return c"sharedarraybuffer".p(),
        js_type::WEAK_MAP => return c"weakmap".p(),
        js_type::WEAK_SET => return c"weakset".p(),
        js_type::WEAK_REF => return c"weakref".p(),
        js_type::FINALIZATION_REGISTRY => return c"finalizationregistry".p(),
        js_type::ITERATOR => return c"iterator".p(),
        js_type::DISPOSABLE_STACK => return c"disposablestack".p(),
        js_type::ASYNC_DISPOSABLE_STACK => return c"asyncdisposablestack".p(),
        js_type::TEMPORAL_INSTANT => return c"temporal.instant".p(),
        js_type::TEMPORAL_DURATION => return c"temporal.duration".p(),
        js_type::TEMPORAL_PLAIN_DATE => return c"temporal.plaindate".p(),
        js_type::TEMPORAL_PLAIN_TIME => return c"temporal.plaintime".p(),
        js_type::TEMPORAL_PLAIN_DATE_TIME => return c"temporal.plaindatetime".p(),
        js_type::TEMPORAL_PLAIN_YEAR_MONTH => return c"temporal.plainyearmonth".p(),
        js_type::TEMPORAL_PLAIN_MONTH_DAY => return c"temporal.plainmonthday".p(),
        js_type::TEMPORAL_ZONED_DATE_TIME => return c"temporal.zoneddatetime".p(),
        js_type::INTL_LOCALE => return c"intl.locale".p(),
        _ => {}
    }
    c"?".p()
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn construct(&self, tree: Ptr<Tree>, rng: Ptr<Random>) {
        self.m().tree = tree;
        self.m().rng = rng;
        self.m().scopes = unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::new();
        self.m().parents = vector::<Ptr<Node>, allocator<Ptr<Node>>>::new();
        self.m().parents_valid = false;
        self.m().used_names = FlatHashSetStringView::new_2();
        self.m().used_names_valid = false;
        self.m().name_counters = UnorderedMapI32String::new();
        self.m().binding_info = UnorderedMapBindingInfo::new();
    }

    pub unsafe fn destroy(&self) {
        self.binding_info.destroy();
        self.name_counters.destroy();
        self.used_names.destroy();
        self.parents.destroy();
        self.scopes.destroy::<(), (), (), ()>();
    }

    /// Must be called after every structural edit done outside the Builder's
    /// own primitives.
    pub unsafe fn invalidate(&self) {
        self.scopes.reset::<(), (), (), ()>(Ptr::null());
        self.m().parents_valid = false;
        // used_names only grows; names of removed code stay reserved, which is
        // harmless.
    }
}

/// Assigns pre-order positions: start on entry, end on exit, each unique.
/// Scope analysis orders declarations and references by these positions
/// (TDZ approximation), so after edits they must reflect tree order rather
/// than the original source offsets, and synthesized nodes must have them.
#[cfg(feature = "redline")]
pub unsafe fn renumber(node: Ptr<Node>, counter: Ptr<i32>) {
    let v = *counter;
    *counter.m() = v.wrapping_add(1);
    node.m().start = v;
    for_each_child(node, move |child: Ptr<Node>| {
        renumber(child, counter);
    });
    let v_2 = *counter;
    *counter.m() = v_2.wrapping_add(1);
    node.m().end = v_2;
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn ensure_analysis(&self) {
        if !eq_unique_ptr(self.scopes, Ptr::null()) {
            return;
        }
        let mut counter: i32 = 0;
        renumber(self.tree.root().cast(), counter.p());
        self.scopes.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(ScopeAnalysis::analyze(self.tree)).0));
    }

    /// Scope analysis and parent map, (re)computed on demand.
    pub unsafe fn scopes(&self) -> Ptr<ScopeAnalysis> {
        self.ensure_analysis();
        self.scopes.deref()
    }

    pub unsafe fn build_parent_map(&self) {
        self.parents.assign_usize(self.tree.id_limit() as usize, Ptr::to(&mut Ptr::null()));
        walk(self.tree.root().cast(), move |node: Ptr<Node>| -> bool {
            for_each_child(node, move |child: Ptr<Node>| {
                if child.id as usize >= self.parents.size() {
                    self.parents.resize_with_value(child.id.wrapping_add(1) as usize, Ptr::to(&mut Ptr::null()));
                }
                *self.parents.index_mut(child.id as usize).m() = node;
            });
            true
        });
        self.m().parents_valid = true;
    }

    pub unsafe fn parent_of(&self, node: Ptr<Node>) -> Ptr<Node> {
        if !self.parents_valid {
            self.build_parent_map();
        }
        if (node.id as usize) < self.parents.size() { *self.parents.index_mut(node.id as usize) } else { Ptr::null() }
    }

    // --- statement lists ---------------------------------------------------------

    pub unsafe fn leading_directives(list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) -> i32 {
        let mut n: i32 = 0;
        for s in rt::values(list.begin().__i, list.end().__i) {
            let e = s.as_mut::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
            if e.is_null() || !e.is_directive {
                break;
            }
            n = n.wrapping_add(1);
        }
        n
    }

    pub unsafe fn for_each_statement_list(
        &self,
        f: impl Fn(Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, Ptr<Node>) + Copy,
    ) {
        walk(self.tree.root().cast(), move |node: Ptr<Node>| -> bool {
            match node.kind {
                NodeKind::Program => {
                    f((*node).cast_mut::<Program>().body.p(), node);
                }
                NodeKind::BlockStatement => {
                    f((*node).cast_mut::<BlockStatement>().body.p(), node);
                }
                NodeKind::SwitchCase => {
                    f((*node).cast_mut::<SwitchCase>().consequent.p(), node);
                }
                NodeKind::StaticBlock => {
                    f((*node).cast_mut::<StaticBlock>().body.p(), node);
                }
                _ => {}
            }
            true
        });
    }

    /// Every insertion point (after directive prologues).
    pub unsafe fn insertion_slots(&self, ret: Ptr<vector<BuilderSlot, allocator<BuilderSlot>>>) {
        *ret.m() = vector::new();
        let _slots = rt::guard(ret);
        self.for_each_statement_list(
            move |list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, owner: Ptr<Node>| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i <= list.size() {
                    ret.push_back(Ptr::to(&mut BuilderSlot { list, index: i, owner }));
                    i = i.wrapping_add(1);
                }
            },
        );
        core::mem::forget(_slots);
    }

    /// Every existing statement position.
    pub unsafe fn statement_slots(&self, ret: Ptr<vector<BuilderSlot, allocator<BuilderSlot>>>) {
        *ret.m() = vector::new();
        let _slots = rt::guard(ret);
        self.for_each_statement_list(
            move |list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, owner: Ptr<Node>| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i < list.size() {
                    ret.push_back(Ptr::to(&mut BuilderSlot { list, index: i, owner }));
                    i += 1;
                }
            },
        );
        core::mem::forget(_slots);
    }

    pub unsafe fn random_insertion_slot(&self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = self.insertion_slots());
        if slots.empty() {
            return BuilderSlot { list: self.tree.root().body.p(), index: 0, owner: self.tree.root().cast() };
        }
        *self.rng.pick_mut(slots)
    }

    pub unsafe fn random_statement_slot(&self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = self.statement_slots());
        if slots.empty() {
            return BuilderSlot { list: Ptr::null(), index: 0, owner: Ptr::null() };
        }
        *self.rng.pick_mut(slots)
    }

    /// The slot holding `statement`, if it sits in a statement list.
    pub unsafe fn slot_of(&self, statement: Ptr<Statement>) -> BuilderSlot {
        let mut result = BuilderSlot::new();
        self.for_each_statement_list({
            let result = result.p();
            move |list: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>, owner: Ptr<Node>| {
                if result.valid() {
                    return;
                }
                let mut i: usize = 0;
                while i < list.size() {
                    if *list.index_mut(i) == statement {
                        *result.m() = BuilderSlot { list, index: i, owner };
                        return;
                    }
                    i += 1;
                }
            }
        });
        result
    }

    pub unsafe fn anchor_node_for(&self, slot: Ptr<BuilderSlot>, position: Ptr<i32>) -> Ptr<Node> {
        // Code inserted at `slot` sees what the previous statement sees (or what
        // the owner sees for the first position).
        let anchor: Ptr<Node> =
            if slot.index > 0 { (*slot.list.index_mut(slot.index.wrapping_sub(1))).cast() } else { slot.owner };
        if !position.is_null() {
            *position.m() = if slot.index > 0 { anchor.end } else { anchor.start };
            if *position < 0 {
                *position.m() = 0;
            }
        }
        anchor
    }

    /// Inserts `statement` at `slot` (anchoring its source positions so that
    /// scope analysis orders it correctly) and invalidates analyses.
    pub unsafe fn insert(&self, slot: Ptr<BuilderSlot>, statement: Ptr<Statement>) {
        let mut position: i32 = 0;
        self.anchor_node_for(slot, position.p());
        anchor(statement.cast(), position);
        slot.list.insert_copy(__wrap_iter::from_ptr(slot.list.begin_mut().add(slot.index as isize)), statement.p());
        self.invalidate();
    }

    pub unsafe fn insert_all(
        &self,
        slot: Ptr<BuilderSlot>,
        statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    ) {
        let mut cursor = *slot;
        for statement in rt::values(statements.begin().__i, statements.end().__i) {
            self.insert(cursor.p(), statement);
            cursor.index = cursor.index.wrapping_add(1);
        }
    }

    pub unsafe fn remove(&self, slot: Ptr<BuilderSlot>) -> Ptr<Statement> {
        if !slot.valid() || slot.index >= slot.list.size() {
            return Ptr::null();
        }
        let removed = *slot.list.index_mut(slot.index);
        slot.list.erase_ptr(__wrap_iter::from_ptr(slot.list.begin_mut().add(slot.index as isize)));
        self.invalidate();
        removed
    }

    /// Replaces `old_node` with `new_node` wherever it is referenced from its
    /// parent. Returns false if `old_node` has no parent.
    pub unsafe fn replace(&self, old_node: Ptr<Node>, new_node: Ptr<Node>) -> bool {
        let parent = self.parent_of(old_node);
        if parent.is_null() {
            return false;
        }
        let mut replaced = false;
        for_each_child_slot(parent, {
            let replaced = replaced.p();
            move |slot: Ptr<Ptr<Node>>| {
                if *slot == old_node {
                    *slot.m() = new_node;
                    *replaced.m() = true;
                }
            }
        });
        if replaced {
            if old_node.start >= 0 {
                anchor(new_node, old_node.start);
            }
            self.invalidate();
        }
        replaced
    }

    /// Replaces a single-statement body (if/loop body) by a block so that more
    /// statements can be inserted next to it. Returns the slot of the original
    /// statement inside the new block.
    pub unsafe fn blockify(&self, statement: Ptr<Statement>) -> BuilderSlot {
        let block = statement.as_mut::<BlockStatement, { BlockStatement::KIND as u8 }>();
        if !block.is_null() {
            return BuilderSlot { list: block.body.p(), index: 0, owner: block.cast() };
        }
        let existing = self.slot_of(statement);
        if existing.valid() {
            return existing;
        }
        let block = ast_builder::block(
            self.tree,
            Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[statement]))).0),
        );
        block.m().start = statement.start;
        block.m().end = statement.end;
        if !self.replace(statement.cast(), block.base.base.p()) {
            return BuilderSlot { list: Ptr::null(), index: 0, owner: Ptr::null() };
        }
        BuilderSlot { list: block.body.p(), index: 0, owner: block.base.base.p() }
    }

    // --- member lists ------------------------------------------------------------

    /// Every position in class bodies and object literals.
    pub unsafe fn member_slots(&self, ret: Ptr<vector<MemberSlot, allocator<MemberSlot>>>) {
        *ret.m() = vector::new();
        let _slots = rt::guard(ret);
        walk(self.tree.root().cast(), move |node: Ptr<Node>| -> bool {
            let body = node.as_mut::<ClassBody, { ClassBody::KIND as u8 }>();
            let size: usize = if !body.is_null() {
                body.members.size()
            } else {
                let object = node.as_mut::<ObjectExpression, { ObjectExpression::KIND as u8 }>();
                if !object.is_null() { object.properties.size() } else { return true }
            };
            let mut i: usize = 0;
            while i <= size {
                ret.push_back_move(MemberSlot { owner: node, index: i });
                i = i.wrapping_add(1);
            }
            true
        });
        core::mem::forget(_slots);
    }

    /// Inserts `member` (a class element, or a property of an object literal)
    /// at `slot` and invalidates analyses.
    pub unsafe fn insert_member(&self, slot: Ptr<MemberSlot>, member: Ptr<Node>) {
        let list: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>> = if slot.owner.is::<{ ClassBody::KIND as u8 }>() {
            (*slot.owner).cast_mut::<ClassBody>().members.p()
        } else {
            (*slot.owner).cast_mut::<ObjectExpression>().properties.p()
        };
        // The new member sees what its predecessor sees.
        let position: i32 =
            if slot.index > 0 { (*list.index_mut(slot.index.wrapping_sub(1))).end } else { slot.owner.start };
        anchor(member, if position < 0 { 0 } else { position });
        list.insert_copy(__wrap_iter::from_ptr(list.begin_mut().add(slot.index as isize)), member.p());
        self.invalidate();
    }

    // --- node queries ---------------------------------------------------------

    // --- node queries ------------------------------------------------------------

    pub unsafe fn collect(&self, ret: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>, pred: Ptr<function_2<*mut Node>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        walk(self.tree.root().cast(), move |node: Ptr<Node>| -> bool {
            if pred.call_2::<_, bool>(node) {
                ret.push_back_copy(node);
            }
            true
        });
        core::mem::forget(_result);
    }

    pub unsafe fn random_node(&self, pred: Ptr<function_2<*mut Node>>) -> Ptr<Node> {
        rt::object!(vector<Ptr<Node>, allocator<Ptr<Node>>>, nodes = self.collect(pred));
        if nodes.empty() {
            return Ptr::null();
        }
        *self.rng.pick_mut(nodes)
    }
}

#[cfg(feature = "redline")]
pub unsafe fn is_pattern_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement
    )
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn role_of(&self, node: Ptr<Node>) -> ExpressionRole {
        if !node.is_expression() {
            return ExpressionRole::NotReplaceable;
        }
        let parent = self.parent_of(node);
        if parent.is_null() {
            return ExpressionRole::NotReplaceable;
        }
        if matches!(node.kind, NodeKind::Super | NodeKind::PrivateIdentifier) || is_pattern_kind(node.kind) {
            return ExpressionRole::NotReplaceable;
        }
        // `{...x}`: the entry must stay a spread (or a property); its argument is
        // the replaceable part.
        if matches!(node.kind, NodeKind::SpreadElement) && matches!(parent.kind, NodeKind::ObjectExpression) {
            return ExpressionRole::NotReplaceable;
        }
        match parent.kind {
            NodeKind::AssignmentExpression => {
                if (*parent).cast_mut::<AssignmentExpression>().left.cast() == node {
                    return if matches!(node.kind, NodeKind::Identifier | NodeKind::MemberExpression) {
                        ExpressionRole::Target
                    } else {
                        ExpressionRole::NotReplaceable
                    };
                }
                ExpressionRole::Value
            }
            NodeKind::UpdateExpression => ExpressionRole::Target,
            NodeKind::ForInStatement => {
                if (*parent).cast_mut::<ForInStatement>().left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::ForOfStatement => {
                if (*parent).cast_mut::<ForOfStatement>().left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::MemberExpression => {
                let m = (*parent).cast_mut::<MemberExpression>();
                if m.property.cast() == node && !m.computed {
                    return ExpressionRole::NotReplaceable;
                }
                if m.object.cast() == node && matches!(node.kind, NodeKind::Super) {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::Property => {
                let p = (*parent).cast_mut::<Property>();
                if p.key.cast() == node && !p.computed {
                    return ExpressionRole::NotReplaceable;
                }
                if p.value.cast() == node && (p.method || !matches!(p.property_kind, PropertyKind::Init)) {
                    return ExpressionRole::NotReplaceable;
                }
                // Patterns: the value is a binding/assignment target.
                let grandparent = self.parent_of(parent);
                if !grandparent.is_null()
                    && matches!(grandparent.kind, NodeKind::ObjectPattern)
                    && p.value.cast() == node
                {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::MethodDefinition | NodeKind::PropertyDefinition => {
                let key: Ptr<Expression> = if matches!(parent.kind, NodeKind::MethodDefinition) {
                    (*parent).cast_mut::<MethodDefinition>().key
                } else {
                    (*parent).cast_mut::<PropertyDefinition>().key
                };
                let computed: bool = if matches!(parent.kind, NodeKind::MethodDefinition) {
                    (*parent).cast_mut::<MethodDefinition>().computed
                } else {
                    (*parent).cast_mut::<PropertyDefinition>().computed
                };
                if key.cast() == node && !computed {
                    return ExpressionRole::NotReplaceable;
                }
                if matches!(parent.kind, NodeKind::MethodDefinition) && key.cast() != node {
                    // the method function
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::VariableDeclarator => {
                if (*parent).cast_mut::<VariableDeclarator>().target.cast() == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data_mut(parent);
                if fn_.name.base.base.p() == node {
                    return ExpressionRole::NotReplaceable;
                }
                for param in rt::values(fn_.params.begin().__i, fn_.params.end().__i) {
                    if param.cast() == node {
                        return ExpressionRole::NotReplaceable;
                    }
                }
                // concise arrow body
                ExpressionRole::Value
            }
            NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                if as_class_data_mut(parent).name.base.base.p() == node {
                    return ExpressionRole::NotReplaceable;
                }
                // heritage
                ExpressionRole::Value
            }
            // the parameter
            NodeKind::LabeledStatement
            | NodeKind::BreakStatement
            | NodeKind::ContinueStatement
            | NodeKind::CatchClause => ExpressionRole::NotReplaceable,
            NodeKind::TaggedTemplateExpression => {
                if (*parent).cast_mut::<TaggedTemplateExpression>().quasi.base.base.p() == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::ChainExpression | NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement => {
                ExpressionRole::NotReplaceable
            }
            NodeKind::AssignmentPattern => {
                if (*parent).cast_mut::<AssignmentPattern>().left.cast() == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::CallExpression => {
                if (*parent).cast_mut::<CallExpression>().callee.cast() == node && matches!(node.kind, NodeKind::Super)
                {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            // `#x in obj` has a PrivateIdentifier on the left (handled above).
            _ => ExpressionRole::Value,
        }
    }

    /// Expression nodes in value position (see ExpressionRole).
    pub unsafe fn value_expressions(&self, ret: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        walk(self.tree.root().cast(), move |node: Ptr<Node>| -> bool {
            if node.is_expression() && matches!(self.role_of(node), ExpressionRole::Value) {
                ret.push_back_move((*node).cast_mut::<Expression>());
            }
            true
        });
        core::mem::forget(_result);
    }

    /// The nearest enclosing statement of `node`.
    pub unsafe fn enclosing_statement(&self, node: Ptr<Node>) -> Ptr<Statement> {
        let mut n = node;
        while !n.is_null() {
            if n.is_statement() {
                return (*n).cast_mut::<Statement>();
            }
            n = self.parent_of(n);
        }
        Ptr::null()
    }

    /// The nearest enclosing function-like node, or nullptr at the top level.
    pub unsafe fn enclosing_function(&self, node: Ptr<Node>) -> Ptr<Node> {
        let mut n = self.parent_of(node);
        while !n.is_null() {
            if n.is_function() {
                return n;
            }
            n = self.parent_of(n);
        }
        Ptr::null()
    }
}

// --- context -----------------------------------------------------------------

#[cfg(feature = "redline")]
pub unsafe fn is_loop_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::ForStatement
            | NodeKind::WhileStatement
            | NodeKind::DoWhileStatement
            | NodeKind::ForInStatement
            | NodeKind::ForOfStatement
    )
}

/// Adds the private names that `body` declares to `names`, unless an inner
/// class declares the same name. A getter and a setter of one name make one
/// entry that code can read and write. `outer` marks the names of a class
/// that is not the innermost one.
#[cfg(feature = "redline")]
pub unsafe fn add_private_names(
    body: Ptr<ClassBody>,
    outer: bool,
    names: Ptr<vector<PrivateName, allocator<PrivateName>>>,
) {
    let inner = names.size();
    let begin = body.members.begin();
    let end = body.members.end();
    while !eq_wrap_iter(begin, end) {
        'next: {
            let member = *begin.deref();
            let mut key: Ptr<Expression> = Ptr::null();
            let mut entry = PrivateName::new();
            entry.outer = outer;
            let field = member.as_::<PropertyDefinition, { PropertyDefinition::KIND as u8 }>();
            if !field.is_null() {
                key = field.key;
                entry.is_static = field.is_static;
            } else {
                let method = member.as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>();
                if !method.is_null() {
                    key = method.key;
                    entry.is_static = method.is_static;
                    entry.readable = !matches!(method.method_kind, MethodKind::Set);
                    entry.writable = matches!(method.method_kind, MethodKind::Set);
                    entry.callable = matches!(method.method_kind, MethodKind::Method);
                }
            }
            let id: Ptr<PrivateIdentifier> = if !key.is_null() {
                key.as_::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>()
            } else {
                Ptr::null()
            };
            if id.is_null() {
                break 'next;
            }
            entry.name = id.name;
            let same = find_if_wrap_iter_wrap_iter(names.begin_mut(), names.end_mut(), {
                let entry = entry.p();
                move |other: Ptr<PrivateName>| eq(other.name, entry.name)
            });
            if eq_wrap_iter(same, names.end_mut()) {
                names.push_back_copy_3(entry.p());
            } else if sub_wrap_iter(same, names.begin_mut()) as usize >= inner {
                // The other accessor of a pair.
                same.m().readable = same.readable || entry.readable;
                same.m().writable = same.writable || entry.writable;
            }
        }
        begin.inc();
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn context_at(&self, ret: Ptr<BuilderContext>, node: Ptr<Node>) {
        *ret.m() = BuilderContext::new();
        let _c = rt::guard(ret);
        // Any function (arrows included) ends the reach of enclosing loops,
        // switches and labels and fixes return/await/yield/strictness.
        let mut code_boundary = false;
        // A non-arrow function, field initializer or static block fixes
        // this/super/arguments.
        let mut this_boundary = false;
        let mut class_resolved = false;
        let mut inner_class_seen = false;
        let mut child: Ptr<Node> = Ptr::null();
        let mut n = node;
        while !n.is_null() {
            match n.kind {
                NodeKind::Program => {
                    if !code_boundary {
                        ret.m().strict = ret.strict || (*n).cast_mut::<Program>().strict;
                    }
                }
                NodeKind::ForStatement
                | NodeKind::WhileStatement
                | NodeKind::DoWhileStatement
                | NodeKind::ForInStatement
                | NodeKind::ForOfStatement => {
                    if !code_boundary && n != node {
                        ret.m().in_loop = true;
                    }
                }
                NodeKind::SwitchStatement => {
                    if !code_boundary && n != node {
                        ret.m().in_switch = true;
                    }
                }
                NodeKind::LabeledStatement => {
                    if !code_boundary && n != node {
                        let labeled = (*n).cast_mut::<LabeledStatement>();
                        ret.labels.push_back_copy(labeled.label.name);
                        if !labeled.body.is_null() && labeled.body.cast() == child && is_loop_kind(labeled.body.kind) {
                            ret.loop_labels.push_back_copy(labeled.label.name);
                        }
                    }
                }
                NodeKind::FunctionDeclaration
                | NodeKind::FunctionExpression
                | NodeKind::ArrowFunctionExpression => 'switch: {
                    if n == node {
                        break 'switch;
                    }
                    let fn_ = as_function_data_mut(n);
                    // Code in the parameter list or body of the function.
                    if !code_boundary {
                        ret.m().in_function = true;
                        ret.m().in_async = fn_.is_async;
                        ret.m().in_generator = fn_.is_generator;
                        ret.m().strict = ret.strict || fn_.strict;
                        code_boundary = true;
                    }
                    if !this_boundary && !fn_.is_arrow {
                        this_boundary = true;
                        ret.m().has_arguments = true;
                        let parent = self.parent_of(n);
                        if !parent.is_null() {
                            let m = parent.as_mut::<MethodDefinition, { MethodDefinition::KIND as u8 }>();
                            if !m.is_null() {
                                if m.value.cast() == n {
                                    ret.m().in_method = true;
                                    ret.m().in_constructor = matches!(m.method_kind, MethodKind::Constructor);
                                    ret.m().static_member = m.is_static;
                                    ret.m().class_this = true;
                                }
                            } else {
                                let p = parent.as_mut::<Property, { Property::KIND as u8 }>();
                                if !p.is_null() {
                                    if p.value.cast() == n
                                        && (p.method || !matches!(p.property_kind, PropertyKind::Init))
                                    {
                                        ret.m().in_method = true; // object literal methods have super too
                                        class_resolved = true;
                                    }
                                }
                            }
                        }
                        if !ret.in_method {
                            class_resolved = true;
                        }
                    }
                }
                NodeKind::PropertyDefinition => {
                    if !code_boundary && child == (*n).cast_mut::<PropertyDefinition>().value.cast() {
                        ret.m().in_class_field = true;
                        ret.m().in_method = true; // super.x is allowed in field initializers
                        ret.m().strict = true;
                        ret.m().in_function = false;
                        ret.m().static_member = (*n).cast_mut::<PropertyDefinition>().is_static;
                        ret.m().class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                NodeKind::StaticBlock => {
                    if !code_boundary {
                        ret.m().in_static_block = true;
                        ret.m().in_method = true;
                        ret.m().strict = true;
                        ret.m().static_member = true;
                        ret.m().class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                NodeKind::ClassBody => {
                    ret.m().strict = true; // class bodies are strict, nested functions too
                    add_private_names((*n).cast_mut::<ClassBody>(), inner_class_seen, ret.private_names.p());
                    inner_class_seen = true;
                }
                NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                    ret.m().strict = true;
                    if ret.in_method && !class_resolved {
                        ret.m().has_super_class = !as_class_data_mut(n).super_class.is_null();
                        class_resolved = true;
                    }
                }
                _ => {}
            }
            child = n;
            n = self.parent_of(n);
        }
        core::mem::forget(_c);
    }

    pub unsafe fn context_at_slot(&self, ret: Ptr<BuilderContext>, slot: Ptr<BuilderSlot>) {
        // A statement list owner (block, case, static block, program) adds no
        // context of its own except: a block that is a loop/switch body is
        // inside that loop/switch, and context_at() deliberately ignores the
        // node's own loop markers.
        self.context_at(ret, slot.owner);
        let _c = rt::guard(ret);
        if matches!(slot.owner.kind, NodeKind::SwitchCase) {
            ret.m().in_switch = true;
        }
        if matches!(slot.owner.kind, NodeKind::StaticBlock) {
            ret.m().in_static_block = true;
            ret.m().in_method = true;
            ret.m().strict = true;
            ret.m().static_member = true;
            ret.m().class_this = true;
            ret.m().in_function = false;
            ret.m().in_loop = false;
            ret.m().in_switch = false;
            ret.labels.clear();
            ret.loop_labels.clear();
        }
        let parent = self.parent_of(slot.owner);
        if !parent.is_null() && is_loop_kind(parent.kind) {
            ret.m().in_loop = true;
        }
        core::mem::forget(_c);
    }
}

// --- variables ---------------------------------------------------------------

/// The type of the instances of a constructor of the typed model that is a
/// property of a namespace (`Temporal.PlainDate`, `Intl.Locale`), or UNKNOWN.
pub unsafe fn namespaced_constructor_type(ns: string_view, name: string_view) -> JsType {
    if eq(ns, string_view::of(c"Intl")) {
        return if eq(name, string_view::of(c"Locale")) { js_type::INTL_LOCALE } else { js_type::UNKNOWN };
    }
    if !eq(ns, string_view::of(c"Temporal")) {
        return js_type::UNKNOWN;
    }
    for entry in rt::each_in(NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL.p()) {
        if eq(entry.name, name) {
            return entry.type_;
        }
    }
    js_type::UNKNOWN
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespacedConstructorTypeStruct {
    pub name: string_view,
    pub type_: JsType,
}

pub static NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL: rt::Const<[NamespacedConstructorTypeStruct; 8]> = rt::Const::new([
    NamespacedConstructorTypeStruct { name: string_view::of(c"Instant"), type_: js_type::TEMPORAL_INSTANT },
    NamespacedConstructorTypeStruct { name: string_view::of(c"Duration"), type_: js_type::TEMPORAL_DURATION },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainDate"), type_: js_type::TEMPORAL_PLAIN_DATE },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainTime"), type_: js_type::TEMPORAL_PLAIN_TIME },
    NamespacedConstructorTypeStruct {
        name: string_view::of(c"PlainDateTime"),
        type_: js_type::TEMPORAL_PLAIN_DATE_TIME,
    },
    NamespacedConstructorTypeStruct {
        name: string_view::of(c"PlainYearMonth"),
        type_: js_type::TEMPORAL_PLAIN_YEAR_MONTH,
    },
    NamespacedConstructorTypeStruct {
        name: string_view::of(c"PlainMonthDay"),
        type_: js_type::TEMPORAL_PLAIN_MONTH_DAY,
    },
    NamespacedConstructorTypeStruct {
        name: string_view::of(c"ZonedDateTime"),
        type_: js_type::TEMPORAL_ZONED_DATE_TIME,
    },
]);

/// `Ns.Name` as two identifiers, or false.
#[cfg(feature = "redline")]
pub unsafe fn namespace_path(e: Ptr<Expression>, ns: Ptr<string_view>, name: Ptr<string_view>) -> bool {
    let member = e.as_::<MemberExpression, { MemberExpression::KIND as u8 }>();
    if member.is_null() || member.computed {
        return false;
    }
    let object = member.object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    let property = member.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
    if object.is_null() || property.is_null() {
        return false;
    }
    *ns.m() = object.name;
    *name.m() = property.name;
    true
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn guess_type(e: Ptr<Expression>) -> JsType {
        if e.is_null() {
            return js_type::UNKNOWN;
        }
        match e.kind {
            NodeKind::NumericLiteral => js_type::NUMBER,
            NodeKind::StringLiteral | NodeKind::TemplateLiteral => js_type::STRING,
            NodeKind::BooleanLiteral => js_type::BOOLEAN,
            NodeKind::BigIntLiteral => js_type::BIGINT,
            NodeKind::NullLiteral => js_type::NULLISH,
            NodeKind::RegExpLiteral => js_type::REGEXP,
            NodeKind::ArrayExpression => js_type::ARRAY,
            NodeKind::ObjectExpression => js_type::OBJECT,
            NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => js_type::FUNCTION,
            NodeKind::ClassExpression => js_type::CLASS,
            NodeKind::Identifier => {
                let mut name = (*e).cast::<Identifier>().name;
                if eq(name, string_view::of(c"undefined")) {
                    return js_type::NULLISH;
                }
                if eq(name, string_view::of(c"NaN")) || eq(name, string_view::of(c"Infinity")) {
                    return js_type::NUMBER;
                }
                js_type::UNKNOWN
            }
            NodeKind::UnaryExpression => {
                let u = (*e).cast::<UnaryExpression>();
                match u.op {
                    UnaryOp::Not | UnaryOp::Delete => js_type::BOOLEAN,
                    UnaryOp::Typeof => js_type::STRING,
                    UnaryOp::Void => js_type::NULLISH,
                    UnaryOp::Minus | UnaryOp::Plus | UnaryOp::BitNot => {
                        if matches!(u.op, UnaryOp::Plus) {
                            js_type::NUMBER
                        } else if Self::guess_type(u.argument) == js_type::BIGINT {
                            js_type::BIGINT
                        } else {
                            js_type::NUMBER
                        }
                    }
                }
            }
            NodeKind::UpdateExpression => js_type::NUMBER,
            NodeKind::BinaryExpression => {
                let b = (*e).cast::<BinaryExpression>();
                match b.op {
                    BinaryOp::Eq
                    | BinaryOp::NotEq
                    | BinaryOp::StrictEq
                    | BinaryOp::StrictNotEq
                    | BinaryOp::LessThan
                    | BinaryOp::LessThanEq
                    | BinaryOp::GreaterThan
                    | BinaryOp::GreaterThanEq
                    | BinaryOp::In
                    | BinaryOp::Instanceof => js_type::BOOLEAN,
                    BinaryOp::Add => {
                        let l = Self::guess_type(b.left);
                        let r = Self::guess_type(b.right);
                        if l == js_type::STRING || r == js_type::STRING {
                            return js_type::STRING;
                        }
                        if l == js_type::NUMBER && r == js_type::NUMBER {
                            return js_type::NUMBER;
                        }
                        if l == js_type::BIGINT && r == js_type::BIGINT {
                            return js_type::BIGINT;
                        }
                        js_type::UNKNOWN
                    }
                    _ => {
                        if Self::guess_type(b.left) == js_type::BIGINT {
                            js_type::BIGINT
                        } else {
                            js_type::NUMBER
                        }
                    }
                }
            }
            NodeKind::LogicalExpression => {
                let l = (*e).cast::<LogicalExpression>();
                let a = Self::guess_type(l.left);
                let b = Self::guess_type(l.right);
                if a == b { a } else { js_type::UNKNOWN }
            }
            NodeKind::ConditionalExpression => {
                let c = (*e).cast::<ConditionalExpression>();
                let a = Self::guess_type(c.consequent);
                let b = Self::guess_type(c.alternate);
                if a == b { a } else { js_type::UNKNOWN }
            }
            NodeKind::AssignmentExpression => Self::guess_type((*e).cast::<AssignmentExpression>().right),
            NodeKind::SequenceExpression => {
                let s = (*e).cast::<SequenceExpression>();
                if s.expressions.empty() { js_type::UNKNOWN } else { Self::guess_type(*s.expressions.back()) }
            }
            NodeKind::AwaitExpression => js_type::UNKNOWN,
            NodeKind::NewExpression => {
                let n = (*e).cast::<NewExpression>();
                let callee = n.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if callee.is_null() {
                    let mut ns = string_view::new();
                    let mut member = string_view::new();
                    if namespace_path(n.callee, ns.p(), member.p()) {
                        let type_ = namespaced_constructor_type(ns, member);
                        if type_ != js_type::UNKNOWN {
                            return type_;
                        }
                    }
                    return js_type::OBJECT;
                }
                let mut name = callee.name;
                if eq(name, string_view::of(c"Array")) {
                    return js_type::ARRAY;
                }
                if eq(name, string_view::of(c"Map")) {
                    return js_type::MAP;
                }
                if eq(name, string_view::of(c"Set")) {
                    return js_type::SET;
                }
                if eq(name, string_view::of(c"WeakMap")) {
                    return js_type::WEAK_MAP;
                }
                if eq(name, string_view::of(c"WeakSet")) {
                    return js_type::WEAK_SET;
                }
                if eq(name, string_view::of(c"WeakRef")) {
                    return js_type::WEAK_REF;
                }
                if eq(name, string_view::of(c"FinalizationRegistry")) {
                    return js_type::FINALIZATION_REGISTRY;
                }
                if eq(name, string_view::of(c"DisposableStack")) {
                    return js_type::DISPOSABLE_STACK;
                }
                if eq(name, string_view::of(c"AsyncDisposableStack")) {
                    return js_type::ASYNC_DISPOSABLE_STACK;
                }
                if eq(name, string_view::of(c"DataView")) {
                    return js_type::DATA_VIEW;
                }
                if eq(name, string_view::of(c"Promise")) {
                    return js_type::PROMISE;
                }
                if eq(name, string_view::of(c"RegExp")) {
                    return js_type::REGEXP;
                }
                if eq(name, string_view::of(c"Date")) {
                    return js_type::DATE;
                }
                if eq(name, string_view::of(c"ArrayBuffer")) {
                    return js_type::ARRAY_BUFFER;
                }
                if eq(name, string_view::of(c"SharedArrayBuffer")) {
                    return js_type::SHARED_ARRAY_BUFFER;
                }
                if eq(name, string_view::of(c"String")) {
                    return js_type::OBJECT;
                }
                if eq(name, string_view::of(c"Number")) {
                    return js_type::OBJECT;
                }
                if name.size() > 5 && name.ends_with_str(c"Array".p()) {
                    // Uint8Array, Float64Array, ...
                    return js_type::TYPED_ARRAY;
                }
                if name.size() > 5 && name.ends_with_str(c"Error".p()) {
                    return js_type::ERROR;
                }
                js_type::OBJECT
            }
            NodeKind::CallExpression => {
                let c = (*e).cast::<CallExpression>();
                let callee = c.callee.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !callee.is_null() {
                    let mut name = callee.name;
                    if eq(name, string_view::of(c"String")) {
                        return js_type::STRING;
                    }
                    if eq(name, string_view::of(c"Number"))
                        || eq(name, string_view::of(c"parseInt"))
                        || eq(name, string_view::of(c"parseFloat"))
                    {
                        return js_type::NUMBER;
                    }
                    if eq(name, string_view::of(c"Boolean")) {
                        return js_type::BOOLEAN;
                    }
                    if eq(name, string_view::of(c"BigInt")) {
                        return js_type::BIGINT;
                    }
                    if eq(name, string_view::of(c"Symbol")) {
                        return js_type::SYMBOL;
                    }
                    if eq(name, string_view::of(c"Array")) {
                        return js_type::ARRAY;
                    }
                    if eq(name, string_view::of(c"Object")) {
                        return js_type::OBJECT;
                    }
                    return js_type::UNKNOWN;
                }
                let mut member = c.callee.as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>();
                if !member.is_null() {
                    let object = member.object.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                    let property = member.property.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                    if !property.is_null() && !member.computed && object.is_null() {
                        // Static factories of namespaced types: Temporal.PlainDate.from(..),
                        // Temporal.now.instant().
                        let mut ns = string_view::new();
                        let mut name = string_view::new();
                        if namespace_path(member.object, ns.p(), name.p()) {
                            if eq(ns, string_view::of(c"Temporal")) && eq(name, string_view::of(c"Now")) {
                                let p = property.name;
                                return if eq(p, string_view::of(c"instant")) {
                                    js_type::TEMPORAL_INSTANT
                                } else if eq(p, string_view::of(c"plainDateISO")) {
                                    js_type::TEMPORAL_PLAIN_DATE
                                } else if eq(p, string_view::of(c"plainTimeISO")) {
                                    js_type::TEMPORAL_PLAIN_TIME
                                } else if eq(p, string_view::of(c"plainDateTimeISO")) {
                                    js_type::TEMPORAL_PLAIN_DATE_TIME
                                } else if eq(p, string_view::of(c"zonedDateTimeISO")) {
                                    js_type::TEMPORAL_ZONED_DATE_TIME
                                } else if eq(p, string_view::of(c"timeZoneId")) {
                                    js_type::STRING
                                } else {
                                    js_type::UNKNOWN
                                };
                            }
                            if !eq(property.name, string_view::of(c"compare")) {
                                let type_ = namespaced_constructor_type(ns, name);
                                if type_ != js_type::UNKNOWN {
                                    return type_;
                                }
                            }
                        }
                    }
                    if object.is_null() || property.is_null() || member.computed {
                        return js_type::UNKNOWN;
                    }
                    let o = object.name;
                    let p = property.name;
                    if eq(o, string_view::of(c"Math")) {
                        return js_type::NUMBER;
                    }
                    if eq(o, string_view::of(c"JSON")) {
                        return if eq(p, string_view::of(c"stringify")) { js_type::STRING } else { js_type::UNKNOWN };
                    }
                    if eq(o, string_view::of(c"Object")) {
                        if eq(p, string_view::of(c"keys"))
                            || eq(p, string_view::of(c"values"))
                            || eq(p, string_view::of(c"entries"))
                            || eq(p, string_view::of(c"getOwnPropertyNames"))
                        {
                            return js_type::ARRAY;
                        }
                        return js_type::OBJECT;
                    }
                    if eq(o, string_view::of(c"Array")) {
                        return js_type::ARRAY;
                    }
                    if eq(o, string_view::of(c"String")) {
                        return js_type::STRING;
                    }
                    if eq(o, string_view::of(c"Number")) {
                        return js_type::NUMBER;
                    }
                    if eq(o, string_view::of(c"Reflect")) && eq(p, string_view::of(c"ownKeys")) {
                        return js_type::ARRAY;
                    }
                    if eq(o, string_view::of(c"Promise")) {
                        return js_type::PROMISE;
                    }
                    if eq(o, string_view::of(c"Iterator")) && !eq(p, string_view::of(c"prototype")) {
                        // Iterator.from, concat, zip, zipKeyed
                        return js_type::ITERATOR;
                    }
                    if eq(p, string_view::of(c"keys"))
                        || eq(p, string_view::of(c"values"))
                        || eq(p, string_view::of(c"entries"))
                        || eq(p, string_view::of(c"matchAll"))
                    {
                        // Arrays, typed arrays, maps, sets and strings return iterators.
                        return js_type::ITERATOR;
                    }
                    return js_type::UNKNOWN;
                }
                js_type::UNKNOWN
            }
            _ => js_type::UNKNOWN,
        }
    }

    pub unsafe fn guess_type_binding(&self, binding: Ptr<Binding>) -> JsType {
        match binding.kind {
            BindingKind::Function | BindingKind::FunctionName => return js_type::FUNCTION,
            BindingKind::Class | BindingKind::ClassName => return js_type::CLASS,
            BindingKind::CatchParameter => return js_type::ERROR,
            BindingKind::Implicit => {
                // arguments
                return js_type::OBJECT;
            }
            BindingKind::Parameter => return js_type::UNKNOWN,
            _ => {}
        }
        if binding.declaration.is_null() {
            return js_type::UNKNOWN;
        }
        let declarator = binding.declaration.as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
        if !declarator.is_null() {
            if declarator.target != binding.identifier.cast() {
                return js_type::UNKNOWN;
            }
            return Self::guess_type(declarator.init);
        }
        js_type::UNKNOWN
    }

    pub unsafe fn to_variable(&self, binding: Ptr<Binding>) -> Variable {
        let mut v = Variable::new();
        v.name = binding.name;
        v.binding = binding;
        v.type_ = self.guess_type_binding(binding);
        v.is_constant = binding.is_constant();
        v
    }

    // --- variables ------------------------------------------------------------

    /// Bindings visible at `node`, innermost first, with type guesses.
    pub unsafe fn visible_at(&self, ret: Ptr<vector<Variable, allocator<Variable>>>, node: Ptr<Node>) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                range = self.scopes().visible_at(node, /* initialized_only= */ true)
            );
            for binding in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                ret.push_back(Ptr::to(&mut self.to_variable(binding)));
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn visible_at_slot(&self, ret: Ptr<vector<Variable, allocator<Variable>>>, slot: Ptr<BuilderSlot>) {
        // The analysis renumbers positions; compute the slot position afterwards.
        let analysis = self.scopes();
        let mut position: i32 = 0;
        self.anchor_node_for(slot, position.p());
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<Ptr<Binding>, allocator<Ptr<Binding>>>,
                range = analysis.visible_in(slot.owner, position, /* initialized_only= */ true)
            );
            for binding in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                ret.push_back(Ptr::to(&mut self.to_variable(binding)));
            }
        }
        core::mem::forget(_result);
    }

    /// Bindings that are declared (only) inside `nodes` and referenced outside
    /// them: removing the nodes, or moving them into a block, would turn those
    /// references into ReferenceErrors. With `block_scoped_only`, `var`
    /// bindings are ignored (they stay visible when hoisted out of a block
    /// that is not a function).
    pub unsafe fn escaping_bindings(
        &self,
        ret: Ptr<vector<Ptr<Binding>, allocator<Ptr<Binding>>>>,
        nodes: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>,
        block_scoped_only: bool,
    ) {
        let analysis = self.scopes(); // renumbers positions first
        let inside = move |n: Ptr<Node>| -> bool {
            let begin = nodes.begin();
            let end = nodes.end();
            while !eq_wrap_iter(begin, end) {
                let root = *begin.deref();
                if root.start <= n.start && n.end <= root.end {
                    return true;
                }
                begin.inc();
            }
            false
        };
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetBinding, seen = FlatHashSetBinding::new());
        for root in rt::values(nodes.begin().__i, nodes.end().__i) {
            let seen = seen.p();
            walk(root, move |n: Ptr<Node>| -> bool {
                let id = n.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if id.is_null() || !analysis.is_declaration(id) {
                    return true;
                }
                let binding = analysis.binding_of(id);
                if binding.is_null() || !seen.insert::<Ptr<Binding>, Ptr<Binding>, ()>(binding).second {
                    return true;
                }
                if block_scoped_only && matches!(binding.kind, BindingKind::Var) {
                    return true;
                }
                // Also declared elsewhere (`var x; ... var x;`): nothing is lost.
                for declaration in rt::values(binding.declarations.begin_mut().__i, binding.declarations.end_mut().__i)
                {
                    if !inside(declaration.base.base.p()) {
                        return true;
                    }
                }
                for reference in rt::values(binding.references.begin_mut().__i, binding.references.end_mut().__i) {
                    if !inside(reference.base.base.p()) {
                        ret.push_back_copy(binding);
                        break;
                    }
                }
                true
            });
        }
        core::mem::forget(_result);
    }

    /// Variables of (roughly) the given type among `candidates`.
    pub unsafe fn of_type(
        ret: Ptr<vector<Variable, allocator<Variable>>>,
        candidates: Ptr<vector<Variable, allocator<Variable>>>,
        type_: JsType,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        for v in rt::each(candidates.begin().__i, candidates.end().__i) {
            if v.type_ == type_ {
                ret.push_back_copy_3(v);
            }
        }
        core::mem::forget(_result);
    }
}

// --- facts about variables ---------------------------------------------------

/// The parameters of the function or class constructor that `binding`
/// declares, or nullptr if `binding` does not declare one.
#[cfg(feature = "redline")]
pub unsafe fn declared_parameters(binding: Ptr<Binding>) -> Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> {
    let mut declaration = binding.declaration;
    if declaration.is_null() {
        return Ptr::null();
    }
    let mut body: Ptr<ClassBody> = Ptr::null();
    let declarator = declaration.as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>();
    if !declarator.is_null() {
        if declarator.target != binding.identifier.cast() || declarator.init.is_null() {
            return Ptr::null();
        }
        declaration = declarator.init.cast();
    }
    let fn_ = declaration.as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>();
    if !fn_.is_null() {
        return rt::base_after!(fn_, Statement, FunctionData).params.p();
    }
    let fn_ = declaration.as_::<FunctionExpression, { FunctionExpression::KIND as u8 }>();
    if !fn_.is_null() {
        return rt::base_after!(fn_, Expression, FunctionData).params.p();
    }
    let fn_ = declaration.as_::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>();
    if !fn_.is_null() {
        return rt::base_after!(fn_, Expression, FunctionData).params.p();
    }
    let cls = declaration.as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>();
    if !cls.is_null() {
        body = rt::base_after!(cls, Statement, ClassData).body;
    } else {
        let cls_expr = declaration.as_::<ClassExpression, { ClassExpression::KIND as u8 }>();
        if !cls_expr.is_null() {
            body = rt::base_after!(cls_expr, Expression, ClassData).body;
        }
    }
    if body.is_null() {
        return Ptr::null();
    }
    let begin = body.members.begin();
    let end = body.members.end();
    while !eq_wrap_iter(begin, end) {
        let member = *begin.deref();
        let method = member.as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>();
        if !method.is_null() && matches!(method.method_kind, MethodKind::Constructor) && !method.value.is_null() {
            return method.value.base_function_data.params.p();
        }
        begin.inc();
    }
    // the implicit constructor
    DECLARED_PARAMETERS_NONE.p()
}

#[cfg(feature = "redline")]
pub static DECLARED_PARAMETERS_NONE: rt::Const<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> =
    rt::Const::new(rt::zeroed());

/// Adds to `info` the parameter types of the function or class that
/// `binding` names. These are the types of the arguments of its first call
/// or `new` in the tree. Generated code calls a function with arguments of
/// its parameter types, and the call stays in the program.
#[cfg(feature = "redline")]
pub unsafe fn derive_parameters(builder: Ptr<Builder>, binding: Ptr<Binding>, info: Ptr<BindingInfo>) {
    let params = declared_parameters(binding);
    if params.is_null() || params.empty() {
        return;
    }
    for reference in rt::values(binding.references.begin().__i, binding.references.end().__i) {
        let parent = builder.parent_of(reference.base.base.p());
        let mut args: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> = Ptr::null();
        if parent.is_null() {
            continue;
        }
        let call = parent.as_mut::<CallExpression, { CallExpression::KIND as u8 }>();
        if !call.is_null() && call.callee == reference.cast() {
            args = call.arguments.p();
        } else {
            let construct = parent.as_mut::<NewExpression, { NewExpression::KIND as u8 }>();
            if !construct.is_null() && construct.callee == reference.cast() {
                args = construct.arguments.p();
            }
        }
        if args.is_null() {
            continue;
        }
        let mut i: usize = 0;
        while i < params.size() {
            let mut type_ = js_type::UNKNOWN;
            if i < args.size() && !(*args.index(i)).is::<{ SpreadElement::KIND as u8 }>() {
                let arg = *args.index(i);
                let mut arg_binding: Ptr<Binding> = Ptr::null();
                let id = arg.as_::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    arg_binding = builder.scopes().binding_of(id);
                }
                type_ = if !arg_binding.is_null() {
                    builder.guess_type_binding(arg_binding)
                } else {
                    Builder::guess_type(arg)
                };
            }
            info.parameters.push_back_copy(type_);
            i += 1;
        }
        return;
    }
}

// The derivations of the different fields are separate functions, so that
// changes of one field do not touch the code of the other fields.

/// Adds to `info` the property keys of the value of `binding`.
#[cfg(feature = "redline")]
pub unsafe fn derive_keys(builder: Ptr<Builder>, binding: Ptr<Binding>, info: Ptr<BindingInfo>) {
    derive_known_keys(builder, binding, info.keys.p());
}

#[cfg(feature = "redline")]
impl Builder {
    /// The entry of `name` in binding_info, derived from the tree if new.
    pub unsafe fn info_entry(&self, name: string_view) -> Ptr<BindingInfo> {
        let it = self.binding_info.find_mut_3(name.p());
        if !unordered_map::eq(it, self.binding_info.end_mut()) {
            return it.second.p();
        }
        // Derive the facts once, for the first binding with this name.
        rt::scoped!(BindingInfo, info = BindingInfo::new());
        let range = self.scopes().bindings();
        let begin = range.begin();
        let end = range.end();
        while !eq_wrap_iter(begin, end) {
            let binding = *begin.deref();
            if eq(binding.name, name) && !matches!(binding.kind, BindingKind::Implicit) {
                derive_parameters(self.p(), binding, info.p());
                derive_keys(self.p(), binding, info.p());
                break;
            }
            begin.inc();
        }
        self.binding_info.try_emplace_move(Ptr::to(&mut self.tree.intern(name)), info.p()).first.second.p()
    }

    // --- facts about variables
    // --------------------------------------------------

    /// The facts about the variable `name`. A generator records here what it
    /// knows about a variable that it declares. If nothing is recorded for
    /// `name` yet, the facts derived from the tree come first (see info_of).
    pub unsafe fn record_info(&self, name: string_view) -> Ptr<BindingInfo> { self.info_entry(name) }

    /// The facts about the variable `name`, or nullptr if nothing is known. If
    /// no generator recorded facts for `name`, this function derives them
    /// from the tree once, for the first binding with this name.
    pub unsafe fn info_of(&self, name: string_view) -> Ptr<BindingInfo> {
        let info = self.info_entry(name);
        if info.parameters.empty() && info.keys.empty() {
            return Ptr::null();
        }
        info
    }

    // --- names -------------------------------------------------------------------

    pub unsafe fn ensure_used_names(&self) {
        if self.used_names_valid {
            return;
        }
        // The analysis' names are views into tree's arena, which outlives the
        // analysis: no copy needed.
        let names = self.scopes().all_names();
        raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert_with_last::<
            raw_hash_set_const_iterator<FlatHashSetPolicy<string_view>, string_view>,
        >(
            &self.used_names,
            raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(&*names),
            raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(&*names),
        );
        self.m().used_names_valid = true;
    }

    // --- names ----------------------------------------------------------------

    /// A name of the form <prefix><n> unused anywhere in the program.
    pub unsafe fn fresh_name(&self, prefix: string_view) -> string_view {
        self.ensure_used_names();
        rt::scoped!(string, key = string::with_string_view(prefix, rt::zeroed!(allocator<i8>)));
        let counter = self.name_counters.index_copy_string(key.p());
        loop {
            let mut candidate = rt::room!(string);
            {
                let v = *counter;
                *counter.m() = v.wrapping_add(1);
                rt::temp!(t, string);
                to_string(t.p().raw(), v);
                add_copy_string(candidate.p(), key.p(), t.live());
            }
            let _candidate = rt::guard(candidate.p());
            if !raw_hash_set_2::<FlatHashSetPolicy<string_view>>::contains::<string, string_view, ()>(
                &self.used_names,
                candidate.p(),
            ) {
                let interned = self.tree.intern(candidate.to_basic_string_view());
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &self.used_names,
                    interned,
                );
                return interned;
            }
        }
    }

    /// Marks `names` as taken for fresh_name() (e.g. the names of a splice
    /// donor). The views may point anywhere; they are copied into the tree.
    pub unsafe fn reserve_names(&self, names: Ptr<FlatHashSetStringView>) {
        self.ensure_used_names();
        let begin = raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(&*names);
        let end = raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(&*names);
        while ne_const_iterator_2(begin.p(), end.p()) {
            let name = *begin.deref::<string_view>();
            if !raw_hash_set_2::<FlatHashSetPolicy<string_view>>::contains::<string_view, string_view, ()>(
                &self.used_names,
                name.p(),
            ) {
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert::<string_view, string_view, StringHash>(
                    &self.used_names,
                    self.tree.intern(name),
                );
            }
            begin.inc();
        }
    }
}

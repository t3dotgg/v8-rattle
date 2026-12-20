// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc, experimental/redline/core/builder.h

use crate::experimental::redline::core_::ast_builder;
use crate::experimental::redline::core_::ast_builder::anchor;
use crate::experimental::redline::core_::known_keys::derive_known_keys;
use crate::experimental::redline::core_::random::Random;
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, BinaryExpression, BinaryOp, BlockStatement,
    CallExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, FunctionData, FunctionDeclaration, FunctionExpression,
    Identifier, LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition, MethodKind, NewExpression,
    Node, NodeKind, ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    SequenceExpression, SpreadElement, Statement, StaticBlock, SwitchCase, TaggedTemplateExpression, UnaryExpression,
    UnaryOp, VariableDeclarator, as_class_data_mut, as_function_data_mut, for_each_child, walk,
};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::experimental::redline::fast::scope::{Binding, BindingKind, ScopeAnalysis};
use crate::experimental::redline::fast::tree::Tree;
use crate::include::v8_maybe::{AssignMove, Destroy};
use crate::lib::unordered_map;
use crate::lib::algorithm::find_if_private_name;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter_ptr_ptr};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::unordered_map::{UnorderedMapBindingInfo, UnorderedMapI32String};
use crate::lib::vector::vector;
use crate::src::copies::lib::string::add_string_copy_string;
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetBinding_2, FlatHashSetPolicy, FlatHashSetStringView,
};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator,
};
use crate::third_party::libc__::src::src::string::to_string;

/// Coarse value types used to pick plausible operands and methods. This is
/// not a type system; it is a guess derived from declarations.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JsType {
    Unknown,
    Number,
    String,
    Boolean,
    BigInt,
    Symbol,
    Nullish,
    Array,
    Object,
    Function,
    Class,
    RegExp,
    Map,
    Set,
    Promise,
    TypedArray,
    ArrayBuffer,
    Date,
    Error,
    /// Builtin object types of the typed model (core/environment_typed.cc).
    DataView,
    SharedArrayBuffer,
    WeakMap,
    WeakSet,
    WeakRef,
    FinalizationRegistry,
    /// iterator helpers: map, filter, take, toArray, ...
    Iterator,
    DisposableStack,
    AsyncDisposableStack,
    TemporalInstant,
    TemporalDuration,
    TemporalPlainDate,
    TemporalPlainTime,
    TemporalPlainDateTime,
    TemporalPlainYearMonth,
    TemporalPlainMonthDay,
    TemporalZonedDateTime,
    IntlLocale,
}

impl JsType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::IntlLocale as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub name: string_view,
    pub type_: JsType,
    /// nullptr for globals/builtins
    pub binding: *mut Binding,
    pub is_constant: bool,
}

impl Variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::new(),
            type_: JsType::Unknown,
            binding: std::ptr::null_mut::<Binding>(),
            is_constant: false,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).name = (*other).name;
        (*this).type_ = (*other).type_;
        (*this).binding = (*other).binding;
        (*this).is_constant = (*other).is_constant;
        this
    }
}

rt::forward!(Variable as AssignMove<*mut Variable, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BindingInfo {
    /// The types of the parameters of a function or of a class constructor,
    /// in order.
    pub parameters: vector<JsType, allocator<JsType>>,
    /// Property keys that the value has.
    pub keys: vector<KnownKey, allocator<KnownKey>>,
}

impl BindingInfo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            parameters: vector::<JsType, allocator<JsType>>::new(),
            keys: vector::<KnownKey, allocator<KnownKey>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            parameters: vector::<JsType, allocator<JsType>>::new_move(&raw mut (*other).parameters),
            keys: vector::<KnownKey, allocator<KnownKey>>::new_move(&raw mut (*other).keys),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<KnownKey, allocator<KnownKey>>::destroy(&raw mut (*this).keys);
        vector::<JsType, allocator<JsType>>::destroy(&raw mut (*this).parameters);
    }
}

rt::forward!(BindingInfo as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for BindingInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut BindingInfo) { BindingInfo::destroy(this) }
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
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).name = (*other).name;
        (*this).is_static = (*other).is_static;
        (*this).readable = (*other).readable;
        (*this).writable = (*other).writable;
        (*this).callable = (*other).callable;
        (*this).outer = (*other).outer;
        this
    }
}

/// A mutable program under construction: a FAST tree plus the analyses and
/// editing primitives mutators and generators need. Analyses are recomputed
/// lazily after structural edits (invalidate()).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builder {
    pub tree: *mut Tree,
    pub rng: *mut Random,
    pub scopes: unique_ptr<ScopeAnalysis, default_delete<ScopeAnalysis>>,
    /// Parent of each node, indexed by Node::id (nullptr for the root and for
    /// nodes created after the map was built).
    pub parents: vector<*mut Node, allocator<*mut Node>>,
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderSlot {
    pub list: *mut vector<*mut Statement, allocator<*mut Statement>>,
    pub index: usize,
    /// Program, BlockStatement, SwitchCase, StaticBlock
    pub owner: *mut Node,
}

impl BuilderSlot {
    #[inline]
    pub unsafe fn valid(this: *const Self) -> bool { !(*this).list.is_null() }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement {
        if (*this).index < vector::<*mut Statement, allocator<*mut Statement>>::size((*this).list) {
            *vector::<*mut Statement, allocator<*mut Statement>>::index_mut((*this).list, (*this).index)
        } else {
            std::ptr::null_mut::<Statement>()
        }
    }
}

// --- member lists ---------------------------------------------------------

/// A position in the member list of a class body or in the property list
/// of an object literal. `index` may equal the list size for an insertion
/// at the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberSlot {
    /// ClassBody or ObjectExpression
    pub owner: *mut Node,
    pub index: usize,
}

// --- syntactic context ----------------------------------------------------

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

impl BuilderContext {
    #[inline]
    pub unsafe fn break_allowed(this: *const Self) -> bool { (*this).in_loop || (*this).in_switch }
}

impl rt::Destroy for BuilderContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuilderContext) { BuilderContext::destroy(this) }
}

impl Builder {
    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { (*this).tree }

    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut Random { (*this).rng }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut Program { Tree::root((*this).tree) }
}

impl BuilderSlot {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            list: std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
            index: 0,
            owner: std::ptr::null_mut::<Node>(),
        }
    }
}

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
            labels: vector::<string_view, allocator<string_view>>::new(),
            loop_labels: vector::<string_view, allocator<string_view>>::new(),
            static_member: false,
            class_this: false,
            private_names: vector::<PrivateName, allocator<PrivateName>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            strict: (*other).strict,
            in_function: (*other).in_function,
            in_async: (*other).in_async,
            in_generator: (*other).in_generator,
            in_loop: (*other).in_loop,
            in_switch: (*other).in_switch,
            in_method: (*other).in_method,
            in_constructor: (*other).in_constructor,
            has_super_class: (*other).has_super_class,
            in_static_block: (*other).in_static_block,
            in_class_field: (*other).in_class_field,
            has_this: (*other).has_this,
            has_arguments: (*other).has_arguments,
            labels: vector::<string_view, allocator<string_view>>::new_copy(&raw const (*other).labels),
            loop_labels: vector::<string_view, allocator<string_view>>::new_copy(&raw const (*other).loop_labels),
            static_member: (*other).static_member,
            class_this: (*other).class_this,
            private_names: vector::<PrivateName, allocator<PrivateName>>::new_copy_vector_3::<21>(
                &raw const (*other).private_names,
            ),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            strict: (*other).strict,
            in_function: (*other).in_function,
            in_async: (*other).in_async,
            in_generator: (*other).in_generator,
            in_loop: (*other).in_loop,
            in_switch: (*other).in_switch,
            in_method: (*other).in_method,
            in_constructor: (*other).in_constructor,
            has_super_class: (*other).has_super_class,
            in_static_block: (*other).in_static_block,
            in_class_field: (*other).in_class_field,
            has_this: (*other).has_this,
            has_arguments: (*other).has_arguments,
            labels: vector::<string_view, allocator<string_view>>::new_move(&raw mut (*other).labels),
            loop_labels: vector::<string_view, allocator<string_view>>::new_move(&raw mut (*other).loop_labels),
            static_member: (*other).static_member,
            class_this: (*other).class_this,
            private_names: vector::<PrivateName, allocator<PrivateName>>::new_move(&raw mut (*other).private_names),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).strict = (*other).strict;
        (*this).in_function = (*other).in_function;
        (*this).in_async = (*other).in_async;
        (*this).in_generator = (*other).in_generator;
        (*this).in_loop = (*other).in_loop;
        (*this).in_switch = (*other).in_switch;
        (*this).in_method = (*other).in_method;
        (*this).in_constructor = (*other).in_constructor;
        (*this).has_super_class = (*other).has_super_class;
        (*this).in_static_block = (*other).in_static_block;
        (*this).in_class_field = (*other).in_class_field;
        (*this).has_this = (*other).has_this;
        (*this).has_arguments = (*other).has_arguments;
        vector::<string_view, allocator<string_view>>::assign_x(&raw mut (*this).labels, &raw const (*other).labels);
        vector::<string_view, allocator<string_view>>::assign_x(
            &raw mut (*this).loop_labels,
            &raw const (*other).loop_labels,
        );
        (*this).static_member = (*other).static_member;
        (*this).class_this = (*other).class_this;
        vector::<PrivateName, allocator<PrivateName>>::assign_x_vector_4::<21>(
            &raw mut (*this).private_names,
            &raw const (*other).private_names,
        );
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        (*this).strict = (*other).strict;
        (*this).in_function = (*other).in_function;
        (*this).in_async = (*other).in_async;
        (*this).in_generator = (*other).in_generator;
        (*this).in_loop = (*other).in_loop;
        (*this).in_switch = (*other).in_switch;
        (*this).in_method = (*other).in_method;
        (*this).in_constructor = (*other).in_constructor;
        (*this).has_super_class = (*other).has_super_class;
        (*this).in_static_block = (*other).in_static_block;
        (*this).in_class_field = (*other).in_class_field;
        (*this).has_this = (*other).has_this;
        (*this).has_arguments = (*other).has_arguments;
        vector::<string_view, allocator<string_view>>::assign_move(&raw mut (*this).labels, &raw mut (*other).labels);
        vector::<string_view, allocator<string_view>>::assign_move(
            &raw mut (*this).loop_labels,
            &raw mut (*other).loop_labels,
        );
        (*this).static_member = (*other).static_member;
        (*this).class_this = (*other).class_this;
        vector::<PrivateName, allocator<PrivateName>>::assign_move(
            &raw mut (*this).private_names,
            &raw mut (*other).private_names,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<PrivateName, allocator<PrivateName>>::destroy(&raw mut (*this).private_names);
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).loop_labels);
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).labels);
    }
}

impl rt::Destroy for Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Builder) { Builder::destroy(this) }
}

pub unsafe fn js_type_name(type_: JsType) -> *const i8 {
    match type_ {
        JsType::Unknown => c"unknown".as_ptr(),
        JsType::Number => c"number".as_ptr(),
        JsType::String => c"string".as_ptr(),
        JsType::Boolean => c"boolean".as_ptr(),
        JsType::BigInt => c"bigint".as_ptr(),
        JsType::Symbol => c"symbol".as_ptr(),
        JsType::Nullish => c"nullish".as_ptr(),
        JsType::Array => c"array".as_ptr(),
        JsType::Object => c"object".as_ptr(),
        JsType::Function => c"function".as_ptr(),
        JsType::Class => c"class".as_ptr(),
        JsType::RegExp => c"regexp".as_ptr(),
        JsType::Map => c"map".as_ptr(),
        JsType::Set => c"set".as_ptr(),
        JsType::Promise => c"promise".as_ptr(),
        JsType::TypedArray => c"typedarray".as_ptr(),
        JsType::ArrayBuffer => c"arraybuffer".as_ptr(),
        JsType::Date => c"date".as_ptr(),
        JsType::Error => c"error".as_ptr(),
        JsType::DataView => c"dataview".as_ptr(),
        JsType::SharedArrayBuffer => c"sharedarraybuffer".as_ptr(),
        JsType::WeakMap => c"weakmap".as_ptr(),
        JsType::WeakSet => c"weakset".as_ptr(),
        JsType::WeakRef => c"weakref".as_ptr(),
        JsType::FinalizationRegistry => c"finalizationregistry".as_ptr(),
        JsType::Iterator => c"iterator".as_ptr(),
        JsType::DisposableStack => c"disposablestack".as_ptr(),
        JsType::AsyncDisposableStack => c"asyncdisposablestack".as_ptr(),
        JsType::TemporalInstant => c"temporal.instant".as_ptr(),
        JsType::TemporalDuration => c"temporal.duration".as_ptr(),
        JsType::TemporalPlainDate => c"temporal.plaindate".as_ptr(),
        JsType::TemporalPlainTime => c"temporal.plaintime".as_ptr(),
        JsType::TemporalPlainDateTime => c"temporal.plaindatetime".as_ptr(),
        JsType::TemporalPlainYearMonth => c"temporal.plainyearmonth".as_ptr(),
        JsType::TemporalPlainMonthDay => c"temporal.plainmonthday".as_ptr(),
        JsType::TemporalZonedDateTime => c"temporal.zoneddatetime".as_ptr(),
        JsType::IntlLocale => c"intl.locale".as_ptr(),
    }
}

impl Builder {
    pub unsafe fn construct(this: *mut Self, tree: *mut Tree, rng: *mut Random) {
        (*this).tree = tree;
        (*this).rng = rng;
        (*this).scopes = unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::new();
        (*this).parents = vector::<*mut Node, allocator<*mut Node>>::new();
        (*this).parents_valid = false;
        (*this).used_names = FlatHashSetStringView::new_2();
        (*this).used_names_valid = false;
        (*this).name_counters = UnorderedMapI32String::new();
        (*this).binding_info = UnorderedMapBindingInfo::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapBindingInfo::destroy_2(&raw mut (*this).binding_info);
        UnorderedMapI32String::destroy_5(&raw mut (*this).name_counters);
        FlatHashSetStringView::destroy_2::<16>(&raw mut (*this).used_names);
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).parents);
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::destroy_2::<()>(&raw mut (*this).scopes);
    }

    /// Must be called after every structural edit done outside the Builder's
    /// own primitives.
    pub unsafe fn invalidate(this: *mut Self) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::reset::<()>(
            &raw mut (*this).scopes,
            std::ptr::null_mut::<ScopeAnalysis>(),
        );
        (*this).parents_valid = false;
        // used_names only grows; names of removed code stay reserved, which is
        // harmless.
    }
}

/// Assigns pre-order positions: start on entry, end on exit, each unique.
/// Scope analysis orders declarations and references by these positions
/// (TDZ approximation), so after edits they must reflect tree order rather
/// than the original source offsets, and synthesized nodes must have them.
pub unsafe fn renumber(node: *mut Node, counter: *mut i32) {
    let v = *counter;
    *counter = v.wrapping_add(1);
    (*node).start = v;
    for_each_child(node, move |child: *mut Node| {
        renumber(child, counter);
    });
    let v_2 = *counter;
    *counter = v_2.wrapping_add(1);
    (*node).end = v_2;
}

impl Builder {
    pub unsafe fn ensure_analysis(this: *mut Self) {
        if !eq_unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>(
            (*this).scopes,
            std::ptr::null_mut::<rt::c_void>(),
        ) {
            return;
        }
        let mut counter: i32 = 0;
        renumber(Tree::root((*this).tree) as *mut Node, &raw mut counter);
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::assign_move_unique_ptr(
            &raw mut (*this).scopes,
            &mut rt::scoped(ScopeAnalysis::analyze((*this).tree)).0,
        );
    }

    /// Scope analysis and parent map, (re)computed on demand.
    pub unsafe fn scopes(this: *mut Self) -> *mut ScopeAnalysis {
        Self::ensure_analysis(this);
        (*this).scopes.deref()
    }

    pub unsafe fn build_parent_map(this: *mut Self) {
        vector::<*mut Node, allocator<*mut Node>>::assign_usize_usize(
            &raw mut (*this).parents,
            Tree::id_limit((*this).tree) as usize,
            &std::ptr::null_mut::<Node>(),
        );
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            for_each_child(node, move |child: *mut Node| {
                if (*child).id as usize >= vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*this).parents) {
                    vector::<*mut Node, allocator<*mut Node>>::resize_with_x(
                        &raw mut (*this).parents,
                        (*child).id.wrapping_add(1) as usize,
                        &std::ptr::null_mut::<Node>(),
                    );
                }
                *vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut (*this).parents, (*child).id as usize) =
                    node;
            });
            true
        });
        (*this).parents_valid = true;
    }

    pub unsafe fn parent_of(this: *mut Self, node: *mut Node) -> *mut Node {
        if !(*this).parents_valid {
            Self::build_parent_map(this);
        }
        if ((*node).id as usize) < vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*this).parents) {
            *vector::<*mut Node, allocator<*mut Node>>::index_mut(&raw mut (*this).parents, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Node>()
        }
    }

    // --- statement lists ---------------------------------------------------------

    pub unsafe fn leading_directives(list: *const vector<*mut Statement, allocator<*mut Statement>>) -> i32 {
        let mut n: i32 = 0;
        for s in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin(list).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end(list).__i,
        ) {
            let e = Node::as_mut::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *mut Node);
            if e.is_null() || !(*e).is_directive {
                break;
            }
            n = n.wrapping_add(1);
        }
        n
    }

    pub unsafe fn for_each_statement_list(
        this: *mut Self,
        f: impl Fn(*mut vector<*mut Statement, allocator<*mut Statement>>, *mut Node) + Copy,
    ) {
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            match (*node).kind {
                NodeKind::Program => {
                    f(&raw mut (*Node::cast_mut::<Program>(node)).body, node);
                }
                NodeKind::BlockStatement => {
                    f(&raw mut (*Node::cast_mut::<BlockStatement>(node)).body, node);
                }
                NodeKind::SwitchCase => {
                    f(&raw mut (*Node::cast_mut::<SwitchCase>(node)).consequent, node);
                }
                NodeKind::StaticBlock => {
                    f(&raw mut (*Node::cast_mut::<StaticBlock>(node)).body, node);
                }
                _ => {}
            }
            true
        });
    }

    /// Every insertion point (after directive prologues).
    pub unsafe fn insertion_slots(ret: *mut vector<BuilderSlot, allocator<BuilderSlot>>, this: *mut Self) {
        *ret = vector::<BuilderSlot, allocator<BuilderSlot>>::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list(
            this,
            move |list: *mut vector<*mut Statement, allocator<*mut Statement>>, owner: *mut Node| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i <= vector::<*mut Statement, allocator<*mut Statement>>::size(list) {
                    vector::<BuilderSlot, allocator<BuilderSlot>>::push_back_move_4(
                        ret,
                        &mut BuilderSlot { list, index: i, owner },
                    );
                    i = i.wrapping_add(1);
                }
            },
        );
        core::mem::forget(_slots);
    }

    /// Every existing statement position.
    pub unsafe fn statement_slots(ret: *mut vector<BuilderSlot, allocator<BuilderSlot>>, this: *mut Self) {
        *ret = vector::<BuilderSlot, allocator<BuilderSlot>>::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list(
            this,
            move |list: *mut vector<*mut Statement, allocator<*mut Statement>>, owner: *mut Node| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i < vector::<*mut Statement, allocator<*mut Statement>>::size(list) {
                    vector::<BuilderSlot, allocator<BuilderSlot>>::push_back_move_4(
                        ret,
                        &mut BuilderSlot { list, index: i, owner },
                    );
                    i += 1;
                }
            },
        );
        core::mem::forget(_slots);
    }

    pub unsafe fn random_insertion_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Self::insertion_slots(this));
        if vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots) {
            return BuilderSlot {
                list: &raw mut (*Tree::root((*this).tree)).body,
                index: 0,
                owner: Tree::root((*this).tree) as *mut Node,
            };
        }
        *Random::pick_mut::<BuilderSlot>((*this).rng, slots)
    }

    pub unsafe fn random_statement_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Self::statement_slots(this));
        if vector::<BuilderSlot, allocator<BuilderSlot>>::empty(slots) {
            return BuilderSlot {
                list: std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        *Random::pick_mut::<BuilderSlot>((*this).rng, slots)
    }

    /// The slot holding `statement`, if it sits in a statement list.
    pub unsafe fn slot_of(this: *mut Self, statement: *mut Statement) -> BuilderSlot {
        let mut result = BuilderSlot::new();
        Self::for_each_statement_list(this, {
            let result = &raw mut result;
            move |list: *mut vector<*mut Statement, allocator<*mut Statement>>, owner: *mut Node| {
                if BuilderSlot::valid(result) {
                    return;
                }
                let mut i: usize = 0;
                while i < vector::<*mut Statement, allocator<*mut Statement>>::size(list) {
                    if *vector::<*mut Statement, allocator<*mut Statement>>::index_mut(list, i) == statement {
                        *result = BuilderSlot { list, index: i, owner };
                        return;
                    }
                    i += 1;
                }
            }
        });
        result
    }

    pub unsafe fn anchor_node_for(this: *mut Self, slot: *const BuilderSlot, position: *mut i32) -> *mut Node {
        // Code inserted at `slot` sees what the previous statement sees (or what
        // the owner sees for the first position).
        let anchor: *mut Node = if (*slot).index > 0 {
            *vector::<*mut Statement, allocator<*mut Statement>>::index_mut((*slot).list, (*slot).index.wrapping_sub(1))
                as *mut Node
        } else {
            (*slot).owner
        };
        if !position.is_null() {
            *position = if (*slot).index > 0 { (*anchor).end } else { (*anchor).start };
            if *position < 0 {
                *position = 0;
            }
        }
        anchor
    }

    /// Inserts `statement` at `slot` (anchoring its source positions so that
    /// scope analysis orders it correctly) and invalidates analyses.
    pub unsafe fn insert(this: *mut Self, slot: *const BuilderSlot, statement: *mut Statement) {
        let mut position: i32 = 0;
        Self::anchor_node_for(this, slot, &raw mut position);
        anchor(statement as *mut Node, position);
        vector::<*mut Statement, allocator<*mut Statement>>::insert_copy(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut((*slot).list)
                    .add((*slot).index as isize),
            ),
            &raw const statement,
        );
        Self::invalidate(this);
    }

    pub unsafe fn insert_all(
        this: *mut Self,
        slot: *const BuilderSlot,
        statements: *const vector<*mut Statement, allocator<*mut Statement>>,
    ) {
        let mut cursor = *slot;
        for statement in rt::values(
            vector::<*mut Statement, allocator<*mut Statement>>::begin(statements).__i,
            vector::<*mut Statement, allocator<*mut Statement>>::end(statements).__i,
        ) {
            Self::insert(this, &raw const cursor, statement);
            cursor.index = cursor.index.wrapping_add(1);
        }
    }

    pub unsafe fn remove(this: *mut Self, slot: *const BuilderSlot) -> *mut Statement {
        if !BuilderSlot::valid(slot)
            || (*slot).index >= vector::<*mut Statement, allocator<*mut Statement>>::size((*slot).list)
        {
            return std::ptr::null_mut::<Statement>();
        }
        let removed = *vector::<*mut Statement, allocator<*mut Statement>>::index_mut((*slot).list, (*slot).index);
        vector::<*mut Statement, allocator<*mut Statement>>::erase_ptr(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                vector::<*mut Statement, allocator<*mut Statement>>::begin_mut((*slot).list)
                    .add((*slot).index as isize),
            ),
        );
        Self::invalidate(this);
        removed
    }

    /// Replaces `old_node` with `new_node` wherever it is referenced from its
    /// parent. Returns false if `old_node` has no parent.
    pub unsafe fn replace(this: *mut Self, old_node: *mut Node, new_node: *mut Node) -> bool {
        let parent = Self::parent_of(this, old_node);
        if parent.is_null() {
            return false;
        }
        let mut replaced = false;
        for_each_child_slot(parent, {
            let replaced = &raw mut replaced;
            move |slot: *mut *mut Node| {
                if *slot == old_node {
                    *slot = new_node;
                    *replaced = true;
                }
            }
        });
        if replaced {
            if (*old_node).start >= 0 {
                anchor(new_node, (*old_node).start);
            }
            Self::invalidate(this);
        }
        replaced
    }

    /// Replaces a single-statement body (if/loop body) by a block so that more
    /// statements can be inserted next to it. Returns the slot of the original
    /// statement inside the new block.
    pub unsafe fn blockify(this: *mut Self, statement: *mut Statement) -> BuilderSlot {
        let block = Node::as_mut::<BlockStatement, { BlockStatement::KIND as u8 }>(statement as *mut Node);
        if !block.is_null() {
            return BuilderSlot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base };
        }
        let existing = Self::slot_of(this, statement);
        if BuilderSlot::valid(&raw const existing) {
            return existing;
        }
        let block = ast_builder::block(
            (*this).tree,
            &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list(
                initializer_list::of(&[statement]),
            ))
            .0,
        );
        (*block).base.base.start = (*statement).base.start;
        (*block).base.base.end = (*statement).base.end;
        if !Self::replace(this, statement as *mut Node, &raw mut (*block).base.base) {
            return BuilderSlot {
                list: std::ptr::null_mut::<vector<*mut Statement, allocator<*mut Statement>>>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        BuilderSlot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base }
    }

    // --- member lists ------------------------------------------------------------

    /// Every position in class bodies and object literals.
    pub unsafe fn member_slots(ret: *mut vector<MemberSlot, allocator<MemberSlot>>, this: *mut Self) {
        *ret = vector::<MemberSlot, allocator<MemberSlot>>::new();
        let _slots = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            let body = Node::as_mut::<ClassBody, { ClassBody::KIND as u8 }>(node);
            let size: usize = if !body.is_null() {
                vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*body).members)
            } else {
                let object = Node::as_mut::<ObjectExpression, { ObjectExpression::KIND as u8 }>(node);
                if !object.is_null() {
                    vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*object).properties)
                } else {
                    return true;
                }
            };
            let mut i: usize = 0;
            while i <= size {
                vector::<MemberSlot, allocator<MemberSlot>>::push_back_move(ret, MemberSlot { owner: node, index: i });
                i = i.wrapping_add(1);
            }
            true
        });
        core::mem::forget(_slots);
    }

    /// Inserts `member` (a class element, or a property of an object literal)
    /// at `slot` and invalidates analyses.
    pub unsafe fn insert_member(this: *mut Self, slot: *const MemberSlot, member: *mut Node) {
        let list: *mut vector<*mut Node, allocator<*mut Node>> = if (*(*slot).owner).is::<{ ClassBody::KIND as u8 }>() {
            &raw mut (*Node::cast_mut::<ClassBody>((*slot).owner)).members
        } else {
            &raw mut (*Node::cast_mut::<ObjectExpression>((*slot).owner)).properties
        };
        // The new member sees what its predecessor sees.
        let position: i32 = if (*slot).index > 0 {
            (**vector::<*mut Node, allocator<*mut Node>>::index_mut(list, (*slot).index.wrapping_sub(1))).end
        } else {
            (*(*slot).owner).start
        };
        anchor(member, if position < 0 { 0 } else { position });
        vector::<*mut Node, allocator<*mut Node>>::insert_copy(
            list,
            __wrap_iter::<*const *mut Node>::from_ptr(
                vector::<*mut Node, allocator<*mut Node>>::begin_mut(list).add((*slot).index as isize),
            ),
            &raw const member,
        );
        Self::invalidate(this);
    }

    // --- node queries ---------------------------------------------------------

    // --- node queries ------------------------------------------------------------

    pub unsafe fn collect(
        ret: *mut vector<*mut Node, allocator<*mut Node>>,
        this: *mut Self,
        pred: *const function_3<*mut Node>,
    ) {
        *ret = vector::<*mut Node, allocator<*mut Node>>::new();
        let _result = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            if <function_3<*mut Node>>::call(pred, node) {
                vector::<*mut Node, allocator<*mut Node>>::push_back_copy(ret, node);
            }
            true
        });
        core::mem::forget(_result);
    }

    pub unsafe fn random_node(this: *mut Self, pred: *const function_3<*mut Node>) -> *mut Node {
        rt::object!(vector<*mut Node, allocator<*mut Node>>, nodes = Self::collect(this, pred));
        if vector::<*mut Node, allocator<*mut Node>>::empty(nodes) {
            return std::ptr::null_mut::<Node>();
        }
        *Random::pick_mut::<*mut Node>((*this).rng, nodes)
    }
}

pub unsafe fn is_pattern_kind(kind: NodeKind) -> bool {
    matches!(
        kind,
        NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement
    )
}

impl Builder {
    pub unsafe fn role_of(this: *mut Self, node: *mut Node) -> ExpressionRole {
        if !(*node).is_expression() {
            return ExpressionRole::NotReplaceable;
        }
        let parent = Self::parent_of(this, node);
        if parent.is_null() {
            return ExpressionRole::NotReplaceable;
        }
        if matches!((*node).kind, NodeKind::Super | NodeKind::PrivateIdentifier) || is_pattern_kind((*node).kind) {
            return ExpressionRole::NotReplaceable;
        }
        // `{...x}`: the entry must stay a spread (or a property); its argument is
        // the replaceable part.
        if matches!((*node).kind, NodeKind::SpreadElement) && matches!((*parent).kind, NodeKind::ObjectExpression) {
            return ExpressionRole::NotReplaceable;
        }
        match (*parent).kind {
            NodeKind::AssignmentExpression => {
                if (*Node::cast_mut::<AssignmentExpression>(parent)).left as *mut Node == node {
                    return if matches!((*node).kind, NodeKind::Identifier | NodeKind::MemberExpression) {
                        ExpressionRole::Target
                    } else {
                        ExpressionRole::NotReplaceable
                    };
                }
                ExpressionRole::Value
            }
            NodeKind::UpdateExpression => ExpressionRole::Target,
            NodeKind::ForInStatement => {
                if (*Node::cast_mut::<ForInStatement>(parent)).left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::ForOfStatement => {
                if (*Node::cast_mut::<ForOfStatement>(parent)).left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::MemberExpression => {
                let m = Node::cast_mut::<MemberExpression>(parent);
                if (*m).property as *mut Node == node && !(*m).computed {
                    return ExpressionRole::NotReplaceable;
                }
                if (*m).object as *mut Node == node && matches!((*node).kind, NodeKind::Super) {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::Property => {
                let p = Node::cast_mut::<Property>(parent);
                if (*p).key as *mut Node == node && !(*p).computed {
                    return ExpressionRole::NotReplaceable;
                }
                if (*p).value as *mut Node == node && ((*p).method || !matches!((*p).property_kind, PropertyKind::Init))
                {
                    return ExpressionRole::NotReplaceable;
                }
                // Patterns: the value is a binding/assignment target.
                let grandparent = Self::parent_of(this, parent);
                if !grandparent.is_null()
                    && matches!((*grandparent).kind, NodeKind::ObjectPattern)
                    && (*p).value as *mut Node == node
                {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::MethodDefinition | NodeKind::PropertyDefinition => {
                let key: *mut Expression = if matches!((*parent).kind, NodeKind::MethodDefinition) {
                    (*Node::cast_mut::<MethodDefinition>(parent)).key
                } else {
                    (*Node::cast_mut::<PropertyDefinition>(parent)).key
                };
                let computed: bool = if matches!((*parent).kind, NodeKind::MethodDefinition) {
                    (*Node::cast_mut::<MethodDefinition>(parent)).computed
                } else {
                    (*Node::cast_mut::<PropertyDefinition>(parent)).computed
                };
                if key as *mut Node == node && !computed {
                    return ExpressionRole::NotReplaceable;
                }
                if matches!((*parent).kind, NodeKind::MethodDefinition) && key as *mut Node != node {
                    // the method function
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::VariableDeclarator => {
                if (*Node::cast_mut::<VariableDeclarator>(parent)).target as *mut Node == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data_mut(parent) as *const FunctionData;
                if &raw mut (*(*fn_).name).base.base == node {
                    return ExpressionRole::NotReplaceable;
                }
                for param in rt::values(
                    vector::<*mut Expression, allocator<*mut Expression>>::begin(&raw const (*fn_).params).__i,
                    vector::<*mut Expression, allocator<*mut Expression>>::end(&raw const (*fn_).params).__i,
                ) {
                    if param as *mut Node == node {
                        return ExpressionRole::NotReplaceable;
                    }
                }
                // concise arrow body
                ExpressionRole::Value
            }
            NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                if &raw mut (*(*as_class_data_mut(parent)).name).base.base == node {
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
                if &raw mut (*(*Node::cast_mut::<TaggedTemplateExpression>(parent)).quasi).base.base == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::ChainExpression | NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement => {
                ExpressionRole::NotReplaceable
            }
            NodeKind::AssignmentPattern => {
                if (*Node::cast_mut::<AssignmentPattern>(parent)).left as *mut Node == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::CallExpression => {
                if (*Node::cast_mut::<CallExpression>(parent)).callee as *mut Node == node
                    && matches!((*node).kind, NodeKind::Super)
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
    pub unsafe fn value_expressions(ret: *mut vector<*mut Expression, allocator<*mut Expression>>, this: *mut Self) {
        *ret = vector::<*mut Expression, allocator<*mut Expression>>::new();
        let _result = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            if (*node).is_expression() && matches!(Self::role_of(this, node), ExpressionRole::Value) {
                vector::<*mut Expression, allocator<*mut Expression>>::push_back_move(
                    ret,
                    Node::cast_mut::<Expression>(node),
                );
            }
            true
        });
        core::mem::forget(_result);
    }

    /// The nearest enclosing statement of `node`.
    pub unsafe fn enclosing_statement(this: *mut Self, node: *mut Node) -> *mut Statement {
        let mut n = node;
        while !n.is_null() {
            if (*n).is_statement() {
                return Node::cast_mut::<Statement>(n);
            }
            n = Self::parent_of(this, n);
        }
        std::ptr::null_mut::<Statement>()
    }

    /// The nearest enclosing function-like node, or nullptr at the top level.
    pub unsafe fn enclosing_function(this: *mut Self, node: *mut Node) -> *mut Node {
        let mut n = Self::parent_of(this, node);
        while !n.is_null() {
            if Node::is_function(n) {
                return n;
            }
            n = Self::parent_of(this, n);
        }
        std::ptr::null_mut::<Node>()
    }
}

// --- context -----------------------------------------------------------------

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
pub unsafe fn add_private_names(
    body: *const ClassBody,
    outer: bool,
    names: *mut vector<PrivateName, allocator<PrivateName>>,
) {
    let inner = vector::<PrivateName, allocator<PrivateName>>::size(names);
    let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*body).members);
    let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        'next: {
            let member = *begin.deref() as *const Node;
            let mut key: *const Expression = std::ptr::null::<Expression>();
            let mut entry = PrivateName::new();
            entry.outer = outer;
            let field = Node::as_::<PropertyDefinition, { PropertyDefinition::KIND as u8 }>(member);
            if !field.is_null() {
                key = (*field).key;
                entry.is_static = (*field).is_static;
            } else {
                let method = Node::as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>(member);
                if !method.is_null() {
                    key = (*method).key;
                    entry.is_static = (*method).is_static;
                    entry.readable = !matches!((*method).method_kind, MethodKind::Set);
                    entry.writable = matches!((*method).method_kind, MethodKind::Set);
                    entry.callable = matches!((*method).method_kind, MethodKind::Method);
                }
            }
            let id: *const PrivateIdentifier = if !key.is_null() {
                Node::as_::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>(key as *const Node)
            } else {
                std::ptr::null::<PrivateIdentifier>()
            };
            if id.is_null() {
                break 'next;
            }
            entry.name = (*id).name;
            let same = find_if_private_name(
                vector::<PrivateName, allocator<PrivateName>>::begin_mut(names),
                vector::<PrivateName, allocator<PrivateName>>::end_mut(names),
                {
                    let entry = &raw const entry;
                    move |other: *const PrivateName| eq((*other).name, (*entry).name)
                },
            );
            if eq_wrap_iter::<PrivateName>(same, vector::<PrivateName, allocator<PrivateName>>::end_mut(names)) {
                vector::<PrivateName, allocator<PrivateName>>::push_back_copy_6(names, &raw const entry);
            } else if sub_wrap_iter_ptr_ptr::<PrivateName>(
                same,
                vector::<PrivateName, allocator<PrivateName>>::begin_mut(names),
            ) as usize
                >= inner
            {
                // The other accessor of a pair.
                (*same.arrow()).readable = (*same.arrow()).readable || entry.readable;
                (*same.arrow()).writable = (*same.arrow()).writable || entry.writable;
            }
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
}

impl Builder {
    pub unsafe fn context_at(ret: *mut BuilderContext, this: *mut Self, node: *mut Node) {
        *ret = BuilderContext::new();
        let _c = rt::guard(ret);
        // Any function (arrows included) ends the reach of enclosing loops,
        // switches and labels and fixes return/await/yield/strictness.
        let mut code_boundary = false;
        // A non-arrow function, field initializer or static block fixes
        // this/super/arguments.
        let mut this_boundary = false;
        let mut class_resolved = false;
        let mut inner_class_seen = false;
        let mut child: *mut Node = std::ptr::null_mut::<Node>();
        let mut n = node;
        while !n.is_null() {
            match (*n).kind {
                NodeKind::Program => {
                    if !code_boundary {
                        (*ret).strict = (*ret).strict || (*Node::cast_mut::<Program>(n)).strict;
                    }
                }
                NodeKind::ForStatement
                | NodeKind::WhileStatement
                | NodeKind::DoWhileStatement
                | NodeKind::ForInStatement
                | NodeKind::ForOfStatement => {
                    if !code_boundary && n != node {
                        (*ret).in_loop = true;
                    }
                }
                NodeKind::SwitchStatement => {
                    if !code_boundary && n != node {
                        (*ret).in_switch = true;
                    }
                }
                NodeKind::LabeledStatement => {
                    if !code_boundary && n != node {
                        let labeled = Node::cast_mut::<LabeledStatement>(n);
                        vector::<string_view, allocator<string_view>>::push_back_copy(
                            &raw mut (*ret).labels,
                            (*(*labeled).label).name,
                        );
                        if !(*labeled).body.is_null()
                            && (*labeled).body as *mut Node == child
                            && is_loop_kind((*(*labeled).body).base.kind)
                        {
                            vector::<string_view, allocator<string_view>>::push_back_copy(
                                &raw mut (*ret).loop_labels,
                                (*(*labeled).label).name,
                            );
                        }
                    }
                }
                NodeKind::FunctionDeclaration
                | NodeKind::FunctionExpression
                | NodeKind::ArrowFunctionExpression => 'switch: {
                    if n == node {
                        break 'switch;
                    }
                    let fn_ = as_function_data_mut(n) as *const FunctionData;
                    // Code in the parameter list or body of the function.
                    if !code_boundary {
                        (*ret).in_function = true;
                        (*ret).in_async = (*fn_).is_async;
                        (*ret).in_generator = (*fn_).is_generator;
                        (*ret).strict = (*ret).strict || (*fn_).strict;
                        code_boundary = true;
                    }
                    if !this_boundary && !(*fn_).is_arrow {
                        this_boundary = true;
                        (*ret).has_arguments = true;
                        let parent = Self::parent_of(this, n);
                        if !parent.is_null() {
                            let m = Node::as_mut::<MethodDefinition, { MethodDefinition::KIND as u8 }>(parent);
                            if !m.is_null() {
                                if (*m).value as *mut Node == n {
                                    (*ret).in_method = true;
                                    (*ret).in_constructor = matches!((*m).method_kind, MethodKind::Constructor);
                                    (*ret).static_member = (*m).is_static;
                                    (*ret).class_this = true;
                                }
                            } else {
                                let p = Node::as_mut::<Property, { Property::KIND as u8 }>(parent);
                                if !p.is_null() {
                                    if (*p).value as *mut Node == n
                                        && ((*p).method || !matches!((*p).property_kind, PropertyKind::Init))
                                    {
                                        (*ret).in_method = true; // object literal methods have super too
                                        class_resolved = true;
                                    }
                                }
                            }
                        }
                        if !(*ret).in_method {
                            class_resolved = true;
                        }
                    }
                }
                NodeKind::PropertyDefinition => {
                    if !code_boundary && child == (*Node::cast_mut::<PropertyDefinition>(n)).value as *mut Node {
                        (*ret).in_class_field = true;
                        (*ret).in_method = true; // super.x is allowed in field initializers
                        (*ret).strict = true;
                        (*ret).in_function = false;
                        (*ret).static_member = (*Node::cast_mut::<PropertyDefinition>(n)).is_static;
                        (*ret).class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                NodeKind::StaticBlock => {
                    if !code_boundary {
                        (*ret).in_static_block = true;
                        (*ret).in_method = true;
                        (*ret).strict = true;
                        (*ret).static_member = true;
                        (*ret).class_this = true;
                        code_boundary = true;
                        this_boundary = true;
                    }
                }
                NodeKind::ClassBody => {
                    (*ret).strict = true; // class bodies are strict, nested functions too
                    add_private_names(Node::cast_mut::<ClassBody>(n), inner_class_seen, &raw mut (*ret).private_names);
                    inner_class_seen = true;
                }
                NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                    (*ret).strict = true;
                    if (*ret).in_method && !class_resolved {
                        (*ret).has_super_class = !(*as_class_data_mut(n)).super_class.is_null();
                        class_resolved = true;
                    }
                }
                _ => {}
            }
            child = n;
            n = Self::parent_of(this, n);
        }
        core::mem::forget(_c);
    }

    pub unsafe fn context_at_slot(ret: *mut BuilderContext, this: *mut Self, slot: *const BuilderSlot) {
        // A statement list owner (block, case, static block, program) adds no
        // context of its own except: a block that is a loop/switch body is
        // inside that loop/switch, and context_at() deliberately ignores the
        // node's own loop markers.
        Self::context_at(ret, this, (*slot).owner);
        let _c = rt::guard(ret);
        if matches!((*(*slot).owner).kind, NodeKind::SwitchCase) {
            (*ret).in_switch = true;
        }
        if matches!((*(*slot).owner).kind, NodeKind::StaticBlock) {
            (*ret).in_static_block = true;
            (*ret).in_method = true;
            (*ret).strict = true;
            (*ret).static_member = true;
            (*ret).class_this = true;
            (*ret).in_function = false;
            (*ret).in_loop = false;
            (*ret).in_switch = false;
            vector::<string_view, allocator<string_view>>::clear(&raw mut (*ret).labels);
            vector::<string_view, allocator<string_view>>::clear(&raw mut (*ret).loop_labels);
        }
        let parent = Self::parent_of(this, (*slot).owner);
        if !parent.is_null() && is_loop_kind((*parent).kind) {
            (*ret).in_loop = true;
        }
        core::mem::forget(_c);
    }
}

// --- variables ---------------------------------------------------------------

/// The type of the instances of a constructor of the typed model that is a
/// property of a namespace (`Temporal.PlainDate`, `Intl.Locale`), or Unknown.
pub unsafe fn namespaced_constructor_type(ns: string_view, name: string_view) -> JsType {
    if eq(ns, string_view::of(c"Intl")) {
        return if eq(name, string_view::of(c"Locale")) { JsType::IntlLocale } else { JsType::Unknown };
    }
    if !eq(ns, string_view::of(c"Temporal")) {
        return JsType::Unknown;
    }
    for entry in rt::each_in(NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL.p()) {
        if eq((*entry).name, name) {
            return (*entry).type_;
        }
    }
    JsType::Unknown
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamespacedConstructorTypeStruct {
    pub name: string_view,
    pub type_: JsType,
}

pub static NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL: rt::Const<[NamespacedConstructorTypeStruct; 8]> = rt::Const::new([
    NamespacedConstructorTypeStruct { name: string_view::of(c"Instant"), type_: JsType::TemporalInstant },
    NamespacedConstructorTypeStruct { name: string_view::of(c"Duration"), type_: JsType::TemporalDuration },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainDate"), type_: JsType::TemporalPlainDate },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainTime"), type_: JsType::TemporalPlainTime },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainDateTime"), type_: JsType::TemporalPlainDateTime },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainYearMonth"), type_: JsType::TemporalPlainYearMonth },
    NamespacedConstructorTypeStruct { name: string_view::of(c"PlainMonthDay"), type_: JsType::TemporalPlainMonthDay },
    NamespacedConstructorTypeStruct { name: string_view::of(c"ZonedDateTime"), type_: JsType::TemporalZonedDateTime },
]);

/// `Ns.Name` as two identifiers, or false.
pub unsafe fn namespace_path(e: *const Expression, ns: *mut string_view, name: *mut string_view) -> bool {
    let member = Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>(e as *const Node);
    if member.is_null() || (*member).computed {
        return false;
    }
    let object = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*member).object as *mut Node);
    let property = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
    if object.is_null() || property.is_null() {
        return false;
    }
    *ns = (*object).name;
    *name = (*property).name;
    true
}

impl Builder {
    pub unsafe fn guess_type(e: *const Expression) -> JsType {
        if e.is_null() {
            return JsType::Unknown;
        }
        match (*e).base.kind {
            NodeKind::NumericLiteral => JsType::Number,
            NodeKind::StringLiteral | NodeKind::TemplateLiteral => JsType::String,
            NodeKind::BooleanLiteral => JsType::Boolean,
            NodeKind::BigIntLiteral => JsType::BigInt,
            NodeKind::NullLiteral => JsType::Nullish,
            NodeKind::RegExpLiteral => JsType::RegExp,
            NodeKind::ArrayExpression => JsType::Array,
            NodeKind::ObjectExpression => JsType::Object,
            NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => JsType::Function,
            NodeKind::ClassExpression => JsType::Class,
            NodeKind::Identifier => {
                let mut name = (*Node::cast::<Identifier>(e as *const Node)).name;
                if eq(name, string_view::of(c"undefined")) {
                    return JsType::Nullish;
                }
                if eq(name, string_view::of(c"NaN")) || eq(name, string_view::of(c"Infinity")) {
                    return JsType::Number;
                }
                JsType::Unknown
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast::<UnaryExpression>(e as *const Node);
                match (*u).op {
                    UnaryOp::Not | UnaryOp::Delete => JsType::Boolean,
                    UnaryOp::Typeof => JsType::String,
                    UnaryOp::Void => JsType::Nullish,
                    UnaryOp::Minus | UnaryOp::Plus | UnaryOp::BitNot => {
                        if matches!((*u).op, UnaryOp::Plus) {
                            JsType::Number
                        } else if matches!(Self::guess_type((*u).argument), JsType::BigInt) {
                            JsType::BigInt
                        } else {
                            JsType::Number
                        }
                    }
                }
            }
            NodeKind::UpdateExpression => JsType::Number,
            NodeKind::BinaryExpression => {
                let b = Node::cast::<BinaryExpression>(e as *const Node);
                match (*b).op {
                    BinaryOp::Eq
                    | BinaryOp::NotEq
                    | BinaryOp::StrictEq
                    | BinaryOp::StrictNotEq
                    | BinaryOp::LessThan
                    | BinaryOp::LessThanEq
                    | BinaryOp::GreaterThan
                    | BinaryOp::GreaterThanEq
                    | BinaryOp::In
                    | BinaryOp::Instanceof => JsType::Boolean,
                    BinaryOp::Add => {
                        let l = Self::guess_type((*b).left);
                        let r = Self::guess_type((*b).right);
                        if matches!(l, JsType::String) || matches!(r, JsType::String) {
                            return JsType::String;
                        }
                        if matches!(l, JsType::Number) && matches!(r, JsType::Number) {
                            return JsType::Number;
                        }
                        if matches!(l, JsType::BigInt) && matches!(r, JsType::BigInt) {
                            return JsType::BigInt;
                        }
                        JsType::Unknown
                    }
                    _ => {
                        if matches!(Self::guess_type((*b).left), JsType::BigInt) {
                            JsType::BigInt
                        } else {
                            JsType::Number
                        }
                    }
                }
            }
            NodeKind::LogicalExpression => {
                let l = Node::cast::<LogicalExpression>(e as *const Node);
                let a = Self::guess_type((*l).left);
                let b = Self::guess_type((*l).right);
                if a == b { a } else { JsType::Unknown }
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast::<ConditionalExpression>(e as *const Node);
                let a = Self::guess_type((*c).consequent);
                let b = Self::guess_type((*c).alternate);
                if a == b { a } else { JsType::Unknown }
            }
            NodeKind::AssignmentExpression => {
                Self::guess_type((*Node::cast::<AssignmentExpression>(e as *const Node)).right)
            }
            NodeKind::SequenceExpression => {
                let s = Node::cast::<SequenceExpression>(e as *const Node);
                if vector::<*mut Expression, allocator<*mut Expression>>::empty(&raw const (*s).expressions) {
                    JsType::Unknown
                } else {
                    Self::guess_type(*vector::<*mut Expression, allocator<*mut Expression>>::back(
                        &raw const (*s).expressions,
                    ))
                }
            }
            NodeKind::AwaitExpression => JsType::Unknown,
            NodeKind::NewExpression => {
                let n = Node::cast::<NewExpression>(e as *const Node);
                let callee = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*n).callee as *mut Node);
                if callee.is_null() {
                    let mut ns = string_view::new();
                    let mut member = string_view::new();
                    if namespace_path((*n).callee, &raw mut ns, &raw mut member) {
                        let type_ = namespaced_constructor_type(ns, member);
                        if !matches!(type_, JsType::Unknown) {
                            return type_;
                        }
                    }
                    return JsType::Object;
                }
                let mut name = (*callee).name;
                if eq(name, string_view::of(c"Array")) {
                    return JsType::Array;
                }
                if eq(name, string_view::of(c"Map")) {
                    return JsType::Map;
                }
                if eq(name, string_view::of(c"Set")) {
                    return JsType::Set;
                }
                if eq(name, string_view::of(c"WeakMap")) {
                    return JsType::WeakMap;
                }
                if eq(name, string_view::of(c"WeakSet")) {
                    return JsType::WeakSet;
                }
                if eq(name, string_view::of(c"WeakRef")) {
                    return JsType::WeakRef;
                }
                if eq(name, string_view::of(c"FinalizationRegistry")) {
                    return JsType::FinalizationRegistry;
                }
                if eq(name, string_view::of(c"DisposableStack")) {
                    return JsType::DisposableStack;
                }
                if eq(name, string_view::of(c"AsyncDisposableStack")) {
                    return JsType::AsyncDisposableStack;
                }
                if eq(name, string_view::of(c"DataView")) {
                    return JsType::DataView;
                }
                if eq(name, string_view::of(c"Promise")) {
                    return JsType::Promise;
                }
                if eq(name, string_view::of(c"RegExp")) {
                    return JsType::RegExp;
                }
                if eq(name, string_view::of(c"Date")) {
                    return JsType::Date;
                }
                if eq(name, string_view::of(c"ArrayBuffer")) {
                    return JsType::ArrayBuffer;
                }
                if eq(name, string_view::of(c"SharedArrayBuffer")) {
                    return JsType::SharedArrayBuffer;
                }
                if eq(name, string_view::of(c"String")) {
                    return JsType::Object;
                }
                if eq(name, string_view::of(c"Number")) {
                    return JsType::Object;
                }
                if name.size() > 5 && name.ends_with_str(c"Array".as_ptr()) {
                    // Uint8Array, Float64Array, ...
                    return JsType::TypedArray;
                }
                if name.size() > 5 && name.ends_with_str(c"Error".as_ptr()) {
                    return JsType::Error;
                }
                JsType::Object
            }
            NodeKind::CallExpression => {
                let c = Node::cast::<CallExpression>(e as *const Node);
                let callee = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    let mut name = (*callee).name;
                    if eq(name, string_view::of(c"String")) {
                        return JsType::String;
                    }
                    if eq(name, string_view::of(c"Number"))
                        || eq(name, string_view::of(c"parseInt"))
                        || eq(name, string_view::of(c"parseFloat"))
                    {
                        return JsType::Number;
                    }
                    if eq(name, string_view::of(c"Boolean")) {
                        return JsType::Boolean;
                    }
                    if eq(name, string_view::of(c"BigInt")) {
                        return JsType::BigInt;
                    }
                    if eq(name, string_view::of(c"Symbol")) {
                        return JsType::Symbol;
                    }
                    if eq(name, string_view::of(c"Array")) {
                        return JsType::Array;
                    }
                    if eq(name, string_view::of(c"Object")) {
                        return JsType::Object;
                    }
                    return JsType::Unknown;
                }
                let mut member =
                    Node::as_mut::<MemberExpression, { MemberExpression::KIND as u8 }>((*c).callee as *mut Node);
                if !member.is_null() {
                    let object = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*member).object as *mut Node);
                    let property =
                        Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
                    if !property.is_null() && !(*member).computed && object.is_null() {
                        // Static factories of namespaced types: Temporal.PlainDate.from(..),
                        // Temporal.now.instant().
                        let mut ns = string_view::new();
                        let mut name = string_view::new();
                        if namespace_path((*member).object, &raw mut ns, &raw mut name) {
                            if eq(ns, string_view::of(c"Temporal")) && eq(name, string_view::of(c"Now")) {
                                let p = (*property).name;
                                return if eq(p, string_view::of(c"instant")) {
                                    JsType::TemporalInstant
                                } else if eq(p, string_view::of(c"plainDateISO")) {
                                    JsType::TemporalPlainDate
                                } else if eq(p, string_view::of(c"plainTimeISO")) {
                                    JsType::TemporalPlainTime
                                } else if eq(p, string_view::of(c"plainDateTimeISO")) {
                                    JsType::TemporalPlainDateTime
                                } else if eq(p, string_view::of(c"zonedDateTimeISO")) {
                                    JsType::TemporalZonedDateTime
                                } else if eq(p, string_view::of(c"timeZoneId")) {
                                    JsType::String
                                } else {
                                    JsType::Unknown
                                };
                            }
                            if !eq((*property).name, string_view::of(c"compare")) {
                                let type_ = namespaced_constructor_type(ns, name);
                                if !matches!(type_, JsType::Unknown) {
                                    return type_;
                                }
                            }
                        }
                    }
                    if object.is_null() || property.is_null() || (*member).computed {
                        return JsType::Unknown;
                    }
                    let o = (*object).name;
                    let p = (*property).name;
                    if eq(o, string_view::of(c"Math")) {
                        return JsType::Number;
                    }
                    if eq(o, string_view::of(c"JSON")) {
                        return if eq(p, string_view::of(c"stringify")) { JsType::String } else { JsType::Unknown };
                    }
                    if eq(o, string_view::of(c"Object")) {
                        if eq(p, string_view::of(c"keys"))
                            || eq(p, string_view::of(c"values"))
                            || eq(p, string_view::of(c"entries"))
                            || eq(p, string_view::of(c"getOwnPropertyNames"))
                        {
                            return JsType::Array;
                        }
                        return JsType::Object;
                    }
                    if eq(o, string_view::of(c"Array")) {
                        return JsType::Array;
                    }
                    if eq(o, string_view::of(c"String")) {
                        return JsType::String;
                    }
                    if eq(o, string_view::of(c"Number")) {
                        return JsType::Number;
                    }
                    if eq(o, string_view::of(c"Reflect")) && eq(p, string_view::of(c"ownKeys")) {
                        return JsType::Array;
                    }
                    if eq(o, string_view::of(c"Promise")) {
                        return JsType::Promise;
                    }
                    if eq(o, string_view::of(c"Iterator")) && !eq(p, string_view::of(c"prototype")) {
                        // Iterator.from, concat, zip, zipKeyed
                        return JsType::Iterator;
                    }
                    if eq(p, string_view::of(c"keys"))
                        || eq(p, string_view::of(c"values"))
                        || eq(p, string_view::of(c"entries"))
                        || eq(p, string_view::of(c"matchAll"))
                    {
                        // Arrays, typed arrays, maps, sets and strings return iterators.
                        return JsType::Iterator;
                    }
                    return JsType::Unknown;
                }
                JsType::Unknown
            }
            _ => JsType::Unknown,
        }
    }

    pub unsafe fn guess_type_binding(this: *mut Self, binding: *const Binding) -> JsType {
        match (*binding).kind {
            BindingKind::Function | BindingKind::FunctionName => return JsType::Function,
            BindingKind::Class | BindingKind::ClassName => return JsType::Class,
            BindingKind::CatchParameter => return JsType::Error,
            BindingKind::Implicit => {
                // arguments
                return JsType::Object;
            }
            BindingKind::Parameter => return JsType::Unknown,
            _ => {}
        }
        if (*binding).declaration.is_null() {
            return JsType::Unknown;
        }
        let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration);
        if !declarator.is_null() {
            if (*declarator).target != (*binding).identifier as *mut Expression {
                return JsType::Unknown;
            }
            return Self::guess_type((*declarator).init);
        }
        JsType::Unknown
    }

    pub unsafe fn to_variable(this: *mut Self, binding: *mut Binding) -> Variable {
        let mut v = Variable::new();
        v.name = (*binding).name;
        v.binding = binding;
        v.type_ = Self::guess_type_binding(this, binding);
        v.is_constant = Binding::is_constant(binding);
        v
    }

    // --- variables ------------------------------------------------------------

    /// Bindings visible at `node`, innermost first, with type guesses.
    pub unsafe fn visible_at(ret: *mut vector<Variable, allocator<Variable>>, this: *mut Self, node: *mut Node) {
        *ret = vector::<Variable, allocator<Variable>>::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<*mut Binding, allocator<*mut Binding>>,
                range = ScopeAnalysis::visible_at(Self::scopes(this), node, /* initialized_only= */ true)
            );
            for binding in rt::values(
                vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(range).__i,
                vector::<*mut Binding, allocator<*mut Binding>>::end_mut(range).__i,
            ) {
                vector::<Variable, allocator<Variable>>::push_back_move_4(ret, &mut Self::to_variable(this, binding));
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn visible_at_slot(
        ret: *mut vector<Variable, allocator<Variable>>,
        this: *mut Self,
        slot: *const BuilderSlot,
    ) {
        // The analysis renumbers positions; compute the slot position afterwards.
        let analysis = Self::scopes(this);
        let mut position: i32 = 0;
        Self::anchor_node_for(this, slot, &raw mut position);
        *ret = vector::<Variable, allocator<Variable>>::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<*mut Binding, allocator<*mut Binding>>,
                range = ScopeAnalysis::visible_in(analysis, (*slot).owner, position, /* initialized_only= */ true)
            );
            for binding in rt::values(
                vector::<*mut Binding, allocator<*mut Binding>>::begin_mut(range).__i,
                vector::<*mut Binding, allocator<*mut Binding>>::end_mut(range).__i,
            ) {
                vector::<Variable, allocator<Variable>>::push_back_move_4(ret, &mut Self::to_variable(this, binding));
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
        ret: *mut vector<*mut Binding, allocator<*mut Binding>>,
        this: *mut Self,
        nodes: *const vector<*mut Node, allocator<*mut Node>>,
        block_scoped_only: bool,
    ) {
        let analysis = Self::scopes(this); // renumbers positions first
        let inside = move |n: *const Node| -> bool {
            let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(nodes);
            let end = vector::<*mut Node, allocator<*mut Node>>::end(nodes);
            while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
                let root = *begin.deref() as *const Node;
                if (*root).start <= (*n).start && (*n).end <= (*root).end {
                    return true;
                }
                __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
            }
            false
        };
        *ret = vector::<*mut Binding, allocator<*mut Binding>>::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetBinding_2, seen = FlatHashSetBinding_2::new());
        for root in rt::values(
            vector::<*mut Node, allocator<*mut Node>>::begin(nodes).__i,
            vector::<*mut Node, allocator<*mut Node>>::end(nodes).__i,
        ) {
            let seen = &raw mut seen;
            walk(root, move |n: *mut Node| -> bool {
                let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>(n);
                if id.is_null() || !ScopeAnalysis::is_declaration(analysis, id) {
                    return true;
                }
                let binding = ScopeAnalysis::binding_of(analysis, id);
                if binding.is_null()
                    || !raw_hash_set_2::<FlatHashSetPolicy<*mut Binding>>::insert(
                        seen as *mut raw_hash_set_2<FlatHashSetPolicy<*mut Binding>>,
                        binding,
                    )
                    .second
                {
                    return true;
                }
                if block_scoped_only && matches!((*binding).kind, BindingKind::Var) {
                    return true;
                }
                // Also declared elsewhere (`var x; ... var x;`): nothing is lost.
                for declaration in rt::values(
                    vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(&raw mut (*binding).declarations)
                        .__i,
                    vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(&raw mut (*binding).declarations)
                        .__i,
                ) {
                    if !inside(&raw const (*declaration).base.base) {
                        return true;
                    }
                }
                for reference in rt::values(
                    vector::<*mut Identifier, allocator<*mut Identifier>>::begin_mut(&raw mut (*binding).references)
                        .__i,
                    vector::<*mut Identifier, allocator<*mut Identifier>>::end_mut(&raw mut (*binding).references).__i,
                ) {
                    if !inside(&raw const (*reference).base.base) {
                        vector::<*mut Binding, allocator<*mut Binding>>::push_back_copy(ret, binding);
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
        ret: *mut vector<Variable, allocator<Variable>>,
        candidates: *const vector<Variable, allocator<Variable>>,
        type_: JsType,
    ) {
        *ret = vector::<Variable, allocator<Variable>>::new();
        let _result = rt::guard(ret);
        for v in rt::each(
            vector::<Variable, allocator<Variable>>::begin(candidates).__i,
            vector::<Variable, allocator<Variable>>::end(candidates).__i,
        ) {
            if (*v).type_ == type_ {
                vector::<Variable, allocator<Variable>>::push_back_copy_6(ret, v);
            }
        }
        core::mem::forget(_result);
    }
}

// --- facts about variables ---------------------------------------------------

/// The parameters of the function or class constructor that `binding`
/// declares, or nullptr if `binding` does not declare one.
pub unsafe fn declared_parameters(
    binding: *const Binding,
) -> *const vector<*mut Expression, allocator<*mut Expression>> {
    let mut declaration = (*binding).declaration as *const Node;
    if declaration.is_null() {
        return std::ptr::null::<vector<*mut Expression, allocator<*mut Expression>>>();
    }
    let mut body: *const ClassBody = std::ptr::null::<ClassBody>();
    let declarator = Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target != (*binding).identifier as *mut Expression || (*declarator).init.is_null() {
            return std::ptr::null::<vector<*mut Expression, allocator<*mut Expression>>>();
        }
        declaration = (*declarator).init as *const Node;
    }
    let fn_ = Node::as_::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*((fn_ as *const u8).add(size_of::<Statement>()) as *const FunctionData)).params;
    }
    let fn_ = Node::as_::<FunctionExpression, { FunctionExpression::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*((fn_ as *const u8).add(size_of::<Expression>()) as *const FunctionData)).params;
    }
    let fn_ = Node::as_::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*((fn_ as *const u8).add(size_of::<Expression>()) as *const FunctionData)).params;
    }
    let cls = Node::as_::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(declaration);
    if !cls.is_null() {
        body = (*cls).base_class_data.body;
    } else {
        let cls_expr = Node::as_::<ClassExpression, { ClassExpression::KIND as u8 }>(declaration);
        if !cls_expr.is_null() {
            body = (*cls_expr).base_class_data.body;
        }
    }
    if body.is_null() {
        return std::ptr::null::<vector<*mut Expression, allocator<*mut Expression>>>();
    }
    let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*body).members);
    let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let member = *begin.deref() as *const Node;
        let method = Node::as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>(member);
        if !method.is_null() && matches!((*method).method_kind, MethodKind::Constructor) && !(*method).value.is_null() {
            return &raw const (*(*method).value).base_function_data.params;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    // the implicit constructor
    DECLARED_PARAMETERS_NONE.p()
}

pub static DECLARED_PARAMETERS_NONE: rt::Const<vector<*mut Expression, allocator<*mut Expression>>> =
    rt::Const::new(rt::zeroed());

/// Adds to `info` the parameter types of the function or class that
/// `binding` names. These are the types of the arguments of its first call
/// or `new` in the tree. Generated code calls a function with arguments of
/// its parameter types, and the call stays in the program.
pub unsafe fn derive_parameters(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    let params = declared_parameters(binding);
    if params.is_null() || vector::<*mut Expression, allocator<*mut Expression>>::empty(params) {
        return;
    }
    for reference in rt::values(
        vector::<*mut Identifier, allocator<*mut Identifier>>::begin(&raw const (*binding).references).__i,
        vector::<*mut Identifier, allocator<*mut Identifier>>::end(&raw const (*binding).references).__i,
    ) {
        let parent = Builder::parent_of(builder, &raw mut (*reference).base.base);
        let mut args: *const vector<*mut Expression, allocator<*mut Expression>> =
            std::ptr::null::<vector<*mut Expression, allocator<*mut Expression>>>();
        if parent.is_null() {
            continue;
        }
        let call = Node::as_mut::<CallExpression, { CallExpression::KIND as u8 }>(parent);
        if !call.is_null() && (*call).callee == reference as *mut Expression {
            args = &raw const (*call).arguments;
        } else {
            let construct = Node::as_mut::<NewExpression, { NewExpression::KIND as u8 }>(parent);
            if !construct.is_null() && (*construct).callee == reference as *mut Expression {
                args = &raw const (*construct).arguments;
            }
        }
        if args.is_null() {
            continue;
        }
        let mut i: usize = 0;
        while i < vector::<*mut Expression, allocator<*mut Expression>>::size(params) {
            let mut type_ = JsType::Unknown;
            if i < vector::<*mut Expression, allocator<*mut Expression>>::size(args)
                && !(**vector::<*mut Expression, allocator<*mut Expression>>::index(args, i))
                    .base
                    .is::<{ SpreadElement::KIND as u8 }>()
            {
                let arg = *vector::<*mut Expression, allocator<*mut Expression>>::index(args, i) as *const Expression;
                let mut arg_binding: *const Binding = std::ptr::null::<Binding>();
                let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(arg as *const Node);
                if !id.is_null() {
                    arg_binding = ScopeAnalysis::binding_of(Builder::scopes(builder), id);
                }
                type_ = if !arg_binding.is_null() {
                    Builder::guess_type_binding(builder, arg_binding)
                } else {
                    Builder::guess_type(arg)
                };
            }
            vector::<JsType, allocator<JsType>>::push_back_copy_4(&raw mut (*info).parameters, type_);
            i += 1;
        }
        return;
    }
}

// The derivations of the different fields are separate functions, so that
// changes of one field do not touch the code of the other fields.

/// Adds to `info` the property keys of the value of `binding`.
pub unsafe fn derive_keys(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    derive_known_keys(builder, binding, &raw mut (*info).keys);
}

impl Builder {
    /// The entry of `name` in binding_info, derived from the tree if new.
    pub unsafe fn info_entry(this: *mut Self, name: string_view) -> *mut BindingInfo {
        let it = UnorderedMapBindingInfo::find_mut(&raw mut (*this).binding_info, &raw const name);
        if !unordered_map::eq::<string_view, BindingInfo>(
            it,
            UnorderedMapBindingInfo::end_mut(&raw mut (*this).binding_info),
        ) {
            return &raw mut (*it.arrow()).second;
        }
        // Derive the facts once, for the first binding with this name.
        rt::scoped!(BindingInfo, info = BindingInfo::new());
        let range = ScopeAnalysis::bindings(Self::scopes(this));
        let mut begin = vector::<*mut Binding, allocator<*mut Binding>>::begin(range);
        let end = vector::<*mut Binding, allocator<*mut Binding>>::end(range);
        while !eq_wrap_iter_wrap_iter::<*mut Binding>(begin, end) {
            let binding = *begin.deref() as *const Binding;
            if eq((*binding).name, name) && !matches!((*binding).kind, BindingKind::Implicit) {
                derive_parameters(this, binding, &raw mut info);
                derive_keys(this, binding, &raw mut info);
                break;
            }
            __wrap_iter::<*const *mut Binding>::inc(&raw mut begin);
        }
        &raw mut (*UnorderedMapBindingInfo::try_emplace_move(
            &raw mut (*this).binding_info,
            &mut Tree::intern((*this).tree, name),
            &raw mut info,
        )
        .first
        .arrow())
        .second
    }

    // --- facts about variables
    // --------------------------------------------------

    /// The facts about the variable `name`. A generator records here what it
    /// knows about a variable that it declares. If nothing is recorded for
    /// `name` yet, the facts derived from the tree come first (see info_of).
    pub unsafe fn record_info(this: *mut Self, name: string_view) -> *mut BindingInfo { Self::info_entry(this, name) }

    /// The facts about the variable `name`, or nullptr if nothing is known. If
    /// no generator recorded facts for `name`, this function derives them
    /// from the tree once, for the first binding with this name.
    pub unsafe fn info_of(this: *mut Self, name: string_view) -> *const BindingInfo {
        let info = Self::info_entry(this, name) as *const BindingInfo;
        if vector::<JsType, allocator<JsType>>::empty(&raw const (*info).parameters)
            && vector::<KnownKey, allocator<KnownKey>>::empty(&raw const (*info).keys)
        {
            return std::ptr::null::<BindingInfo>();
        }
        info
    }

    // --- names -------------------------------------------------------------------

    pub unsafe fn ensure_used_names(this: *mut Self) {
        if (*this).used_names_valid {
            return;
        }
        // The analysis' names are views into tree's arena, which outlives the
        // analysis: no copy needed.
        let names = ScopeAnalysis::all_names(Self::scopes(this));
        raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert_with_last::<
            raw_hash_set_const_iterator<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>>,
        >(
            &raw mut (*this).used_names.base,
            raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(
                names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>,
            ),
            raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(
                names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>,
            ),
        );
        (*this).used_names_valid = true;
    }

    // --- names ----------------------------------------------------------------

    /// A name of the form <prefix><n> unused anywhere in the program.
    pub unsafe fn fresh_name(this: *mut Self, prefix: string_view) -> string_view {
        Self::ensure_used_names(this);
        rt::scoped!(string, key = string::with_t(prefix, rt::zeroed!(allocator<i8>)));
        let counter = UnorderedMapI32String::index_copy_5(&raw mut (*this).name_counters, &raw const key);
        loop {
            let mut candidate = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p(), {
                    let v = *counter;
                    *counter = v.wrapping_add(1);
                    v
                });
                add_string_copy_string(&raw mut candidate, &raw const key, t.live());
            }
            let _candidate = rt::guard(&raw mut candidate);
            if !raw_hash_set_2::<FlatHashSetPolicy<string_view>>::contains_string(
                &raw const (*this).used_names.base,
                &raw const candidate,
            ) {
                let interned = Tree::intern((*this).tree, string::to_string_view(&raw const candidate));
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(&raw mut (*this).used_names.base, interned);
                return interned;
            }
        }
    }

    /// Marks `names` as taken for fresh_name() (e.g. the names of a splice
    /// donor). The views may point anywhere; they are copied into the tree.
    pub unsafe fn reserve_names(this: *mut Self, names: *const FlatHashSetStringView) {
        Self::ensure_used_names(this);
        let mut begin = raw_hash_set_2::<FlatHashSetPolicy<string_view>>::begin::<string_view>(
            names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>,
        );
        let end = raw_hash_set_2::<FlatHashSetPolicy<string_view>>::end::<string_view>(
            names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>,
        );
        while ne_const_iterator::<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>>(
            &raw const begin,
            &raw const end,
        ) {
            let name = *raw_hash_set_const_iterator::<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>>::deref::<string_view>(&raw const begin);
            if !raw_hash_set_2::<FlatHashSetPolicy<string_view>>::contains::<
                string_view,
                string_view,
                string_view,
                FlatHashSetPolicy<string_view>,
                StringHash,
            >(&raw const (*this).used_names.base, &raw const name)
            {
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(
                    &raw mut (*this).used_names.base,
                    Tree::intern((*this).tree, name),
                );
            }
            raw_hash_set_const_iterator::<raw_hash_set_iterator<FlatHashSetPolicy<string_view>, string_view>>::inc(
                &raw mut begin,
            );
        }
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc, experimental/redline/core/builder.h

use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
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
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetBinding_2, FlatHashSetStringView};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::{Dtor, OpAssign};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_map;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::find_if_wrap_iter;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::function_3;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::initializer_list::initializer_list;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter_ptr_ptr};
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
    ne_const_iterator, raw_hash_set_2, raw_hash_set_const_iterator,
};
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::libc__::src::src::string::to_string;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;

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
    pub binding: *mut Binding,
    pub is_constant: bool,
}

#[cfg(feature = "redline")]
impl Variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { name: string_view::new(), type_: js_type::UNKNOWN, binding: ptr::null_mut(), is_constant: false }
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

#[cfg(feature = "redline")]
rt::forward!(Variable as OpAssign<*mut Variable, (), (), ()>: op_assign(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);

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
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            parameters: vector::new_move(&raw mut (*other).parameters),
            keys: vector::new_move(&raw mut (*other).keys),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy(&raw mut (*this).keys);
        vector::destroy(&raw mut (*this).parameters);
    }
}

#[cfg(feature = "redline")]
rt::forward!(BindingInfo as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

#[cfg(feature = "redline")]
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
#[cfg(feature = "redline")]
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
#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderSlot {
    pub list: *mut vector<*mut Statement, allocator<*mut Statement>>,
    pub index: usize,
    /// Program, BlockStatement, SwitchCase, StaticBlock
    pub owner: *mut Node,
}

#[cfg(feature = "redline")]
impl BuilderSlot {
    #[inline]
    pub unsafe fn valid(this: *const Self) -> bool { !(*this).list.is_null() }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> *mut Statement {
        if (*this).index < vector::size((*this).list) {
            *vector::index_mut((*this).list, (*this).index)
        } else {
            ptr::null_mut()
        }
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
    pub owner: *mut Node,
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
    pub unsafe fn break_allowed(this: *const Self) -> bool { (*this).in_loop || (*this).in_switch }
}

#[cfg(feature = "redline")]
impl rt::Destroy for BuilderContext {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuilderContext) { BuilderContext::destroy(this) }
}

#[cfg(feature = "redline")]
impl Builder {
    #[inline]
    pub unsafe fn tree(this: *mut Self) -> *mut Tree { (*this).tree }

    #[inline]
    pub unsafe fn rng(this: *mut Self) -> *mut Random { (*this).rng }

    #[inline]
    pub unsafe fn root(this: *mut Self) -> *mut Program { Tree::root((*this).tree) }
}

#[cfg(feature = "redline")]
impl BuilderSlot {
    #[inline]
    pub unsafe fn new() -> Self { Self { list: ptr::null_mut(), index: 0, owner: ptr::null_mut() } }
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
            labels: vector::new_copy(&raw const (*other).labels),
            loop_labels: vector::new_copy(&raw const (*other).loop_labels),
            static_member: (*other).static_member,
            class_this: (*other).class_this,
            private_names: vector::new_copy_vector_2::<21>(&raw const (*other).private_names),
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
            labels: vector::new_move(&raw mut (*other).labels),
            loop_labels: vector::new_move(&raw mut (*other).loop_labels),
            static_member: (*other).static_member,
            class_this: (*other).class_this,
            private_names: vector::new_move(&raw mut (*other).private_names),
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
        vector::assign_value(&raw mut (*this).labels, &raw const (*other).labels);
        vector::assign_value(&raw mut (*this).loop_labels, &raw const (*other).loop_labels);
        (*this).static_member = (*other).static_member;
        (*this).class_this = (*other).class_this;
        vector::assign_value_vector_2::<21>(&raw mut (*this).private_names, &raw const (*other).private_names);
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
        vector::assign_move(&raw mut (*this).labels, &raw mut (*other).labels);
        vector::assign_move(&raw mut (*this).loop_labels, &raw mut (*other).loop_labels);
        (*this).static_member = (*other).static_member;
        (*this).class_this = (*other).class_this;
        vector::assign_move(&raw mut (*this).private_names, &raw mut (*other).private_names);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::destroy(&raw mut (*this).private_names);
        vector::destroy(&raw mut (*this).loop_labels);
        vector::destroy(&raw mut (*this).labels);
    }
}

#[cfg(feature = "redline")]
impl rt::Destroy for Builder {
    #[inline(always)]
    unsafe fn destroy(this: *mut Builder) { Builder::destroy(this) }
}

pub unsafe fn js_type_name(type_: JsType) -> *const i8 {
    match type_ {
        js_type::UNKNOWN => return c"unknown".as_ptr(),
        js_type::NUMBER => return c"number".as_ptr(),
        js_type::STRING => return c"string".as_ptr(),
        js_type::BOOLEAN => return c"boolean".as_ptr(),
        js_type::BIGINT => return c"bigint".as_ptr(),
        js_type::SYMBOL => return c"symbol".as_ptr(),
        js_type::NULLISH => return c"nullish".as_ptr(),
        js_type::ARRAY => return c"array".as_ptr(),
        js_type::OBJECT => return c"object".as_ptr(),
        js_type::FUNCTION => return c"function".as_ptr(),
        js_type::CLASS => return c"class".as_ptr(),
        js_type::REGEXP => return c"regexp".as_ptr(),
        js_type::MAP => return c"map".as_ptr(),
        js_type::SET => return c"set".as_ptr(),
        js_type::PROMISE => return c"promise".as_ptr(),
        js_type::TYPED_ARRAY => return c"typedarray".as_ptr(),
        js_type::ARRAY_BUFFER => return c"arraybuffer".as_ptr(),
        js_type::DATE => return c"date".as_ptr(),
        js_type::ERROR => return c"error".as_ptr(),
        js_type::DATA_VIEW => return c"dataview".as_ptr(),
        js_type::SHARED_ARRAY_BUFFER => return c"sharedarraybuffer".as_ptr(),
        js_type::WEAK_MAP => return c"weakmap".as_ptr(),
        js_type::WEAK_SET => return c"weakset".as_ptr(),
        js_type::WEAK_REF => return c"weakref".as_ptr(),
        js_type::FINALIZATION_REGISTRY => return c"finalizationregistry".as_ptr(),
        js_type::ITERATOR => return c"iterator".as_ptr(),
        js_type::DISPOSABLE_STACK => return c"disposablestack".as_ptr(),
        js_type::ASYNC_DISPOSABLE_STACK => return c"asyncdisposablestack".as_ptr(),
        js_type::TEMPORAL_INSTANT => return c"temporal.instant".as_ptr(),
        js_type::TEMPORAL_DURATION => return c"temporal.duration".as_ptr(),
        js_type::TEMPORAL_PLAIN_DATE => return c"temporal.plaindate".as_ptr(),
        js_type::TEMPORAL_PLAIN_TIME => return c"temporal.plaintime".as_ptr(),
        js_type::TEMPORAL_PLAIN_DATE_TIME => return c"temporal.plaindatetime".as_ptr(),
        js_type::TEMPORAL_PLAIN_YEAR_MONTH => return c"temporal.plainyearmonth".as_ptr(),
        js_type::TEMPORAL_PLAIN_MONTH_DAY => return c"temporal.plainmonthday".as_ptr(),
        js_type::TEMPORAL_ZONED_DATE_TIME => return c"temporal.zoneddatetime".as_ptr(),
        js_type::INTL_LOCALE => return c"intl.locale".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn construct(this: *mut Self, tree: *mut Tree, rng: *mut Random) {
        (*this).tree = tree;
        (*this).rng = rng;
        (*this).scopes = unique_ptr::new();
        (*this).parents = vector::new();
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
        vector::destroy(&raw mut (*this).parents);
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::destroy_2::<()>(&raw mut (*this).scopes);
    }

    /// Must be called after every structural edit done outside the Builder's
    /// own primitives.
    pub unsafe fn invalidate(this: *mut Self) {
        unique_ptr::<ScopeAnalysis, default_delete<ScopeAnalysis>>::reset::<()>(
            &raw mut (*this).scopes,
            ptr::null_mut(),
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
#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn ensure_analysis(this: *mut Self) {
        if !eq_unique_ptr((*this).scopes, ptr::null_mut()) {
            return;
        }
        let mut counter: i32 = 0;
        renumber(Tree::root((*this).tree) as *mut Node, &raw mut counter);
        unique_ptr::assign_move_unique_ptr(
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
        vector::assign_usize(&raw mut (*this).parents, Tree::id_limit((*this).tree) as usize, &ptr::null_mut::<Node>());
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            for_each_child(node, move |child: *mut Node| {
                if (*child).id as usize >= vector::size(&raw const (*this).parents) {
                    vector::resize_with_value(
                        &raw mut (*this).parents,
                        (*child).id.wrapping_add(1) as usize,
                        &ptr::null_mut::<Node>(),
                    );
                }
                *vector::index_mut(&raw mut (*this).parents, (*child).id as usize) = node;
            });
            true
        });
        (*this).parents_valid = true;
    }

    pub unsafe fn parent_of(this: *mut Self, node: *mut Node) -> *mut Node {
        if !(*this).parents_valid {
            Self::build_parent_map(this);
        }
        if ((*node).id as usize) < vector::size(&raw const (*this).parents) {
            *vector::index_mut(&raw mut (*this).parents, (*node).id as usize)
        } else {
            ptr::null_mut()
        }
    }

    // --- statement lists ---------------------------------------------------------

    pub unsafe fn leading_directives(list: *const vector<*mut Statement, allocator<*mut Statement>>) -> i32 {
        let mut n: i32 = 0;
        for s in rt::values(vector::begin(list).__i, vector::end(list).__i) {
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
        *ret = vector::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list(
            this,
            move |list: *mut vector<*mut Statement, allocator<*mut Statement>>, owner: *mut Node| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i <= vector::size(list) {
                    vector::push_back_move_3(ret, &mut BuilderSlot { list, index: i, owner });
                    i = i.wrapping_add(1);
                }
            },
        );
        core::mem::forget(_slots);
    }

    /// Every existing statement position.
    pub unsafe fn statement_slots(ret: *mut vector<BuilderSlot, allocator<BuilderSlot>>, this: *mut Self) {
        *ret = vector::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list(
            this,
            move |list: *mut vector<*mut Statement, allocator<*mut Statement>>, owner: *mut Node| {
                let first = Self::leading_directives(list) as usize;
                let mut i = first;
                while i < vector::size(list) {
                    vector::push_back_move_3(ret, &mut BuilderSlot { list, index: i, owner });
                    i += 1;
                }
            },
        );
        core::mem::forget(_slots);
    }

    pub unsafe fn random_insertion_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Self::insertion_slots(this));
        if vector::empty(slots) {
            return BuilderSlot {
                list: &raw mut (*Tree::root((*this).tree)).body,
                index: 0,
                owner: Tree::root((*this).tree) as *mut Node,
            };
        }
        *Random::pick_mut((*this).rng, slots)
    }

    pub unsafe fn random_statement_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(vector<BuilderSlot, allocator<BuilderSlot>>, slots = Self::statement_slots(this));
        if vector::empty(slots) {
            return BuilderSlot { list: ptr::null_mut(), index: 0, owner: ptr::null_mut() };
        }
        *Random::pick_mut((*this).rng, slots)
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
                while i < vector::size(list) {
                    if *vector::index_mut(list, i) == statement {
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
            *vector::index_mut((*slot).list, (*slot).index.wrapping_sub(1)) as *mut Node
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
        vector::insert_copy(
            (*slot).list,
            __wrap_iter::from_ptr(vector::begin_mut((*slot).list).add((*slot).index as isize)),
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
        for statement in rt::values(vector::begin(statements).__i, vector::end(statements).__i) {
            Self::insert(this, &raw const cursor, statement);
            cursor.index = cursor.index.wrapping_add(1);
        }
    }

    pub unsafe fn remove(this: *mut Self, slot: *const BuilderSlot) -> *mut Statement {
        if !BuilderSlot::valid(slot) || (*slot).index >= vector::size((*slot).list) {
            return ptr::null_mut();
        }
        let removed = *vector::index_mut((*slot).list, (*slot).index);
        vector::erase_ptr(
            (*slot).list,
            __wrap_iter::from_ptr(vector::begin_mut((*slot).list).add((*slot).index as isize)),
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
            return BuilderSlot { list: &raw mut (*block).body, index: 0, owner: block as *mut Node };
        }
        let existing = Self::slot_of(this, statement);
        if BuilderSlot::valid(&raw const existing) {
            return existing;
        }
        let block = ast_builder::block(
            (*this).tree,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[statement]))).0,
        );
        (*block).base.base.start = (*statement).base.start;
        (*block).base.base.end = (*statement).base.end;
        if !Self::replace(this, statement as *mut Node, &raw mut (*block).base.base) {
            return BuilderSlot { list: ptr::null_mut(), index: 0, owner: ptr::null_mut() };
        }
        BuilderSlot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base }
    }

    // --- member lists ------------------------------------------------------------

    /// Every position in class bodies and object literals.
    pub unsafe fn member_slots(ret: *mut vector<MemberSlot, allocator<MemberSlot>>, this: *mut Self) {
        *ret = vector::new();
        let _slots = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            let body = Node::as_mut::<ClassBody, { ClassBody::KIND as u8 }>(node);
            let size: usize = if !body.is_null() {
                vector::size(&raw const (*body).members)
            } else {
                let object = Node::as_mut::<ObjectExpression, { ObjectExpression::KIND as u8 }>(node);
                if !object.is_null() { vector::size(&raw const (*object).properties) } else { return true }
            };
            let mut i: usize = 0;
            while i <= size {
                vector::push_back(ret, MemberSlot { owner: node, index: i });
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
            (**vector::index_mut(list, (*slot).index.wrapping_sub(1))).end
        } else {
            (*(*slot).owner).start
        };
        anchor(member, if position < 0 { 0 } else { position });
        vector::insert_copy(
            list,
            __wrap_iter::from_ptr(vector::begin_mut(list).add((*slot).index as isize)),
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            if function_3::call(pred, node) {
                vector::push_back_copy(ret, node);
            }
            true
        });
        core::mem::forget(_result);
    }

    pub unsafe fn random_node(this: *mut Self, pred: *const function_3<*mut Node>) -> *mut Node {
        rt::object!(vector<*mut Node, allocator<*mut Node>>, nodes = Self::collect(this, pred));
        if vector::empty(nodes) {
            return ptr::null_mut();
        }
        *Random::pick_mut((*this).rng, nodes)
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
                for param in
                    rt::values(vector::begin(&raw const (*fn_).params).__i, vector::end(&raw const (*fn_).params).__i)
                {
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        walk(Tree::root((*this).tree) as *mut Node, move |node: *mut Node| -> bool {
            if (*node).is_expression() && matches!(Self::role_of(this, node), ExpressionRole::Value) {
                vector::push_back(ret, Node::cast_mut::<Expression>(node));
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
        ptr::null_mut()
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
        ptr::null_mut()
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
    body: *const ClassBody,
    outer: bool,
    names: *mut vector<PrivateName, allocator<PrivateName>>,
) {
    let inner = vector::size(names);
    let mut begin = vector::begin(&raw const (*body).members);
    let end = vector::end(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter(begin, end) {
        'next: {
            let member = *begin.deref() as *const Node;
            let mut key: *const Expression = ptr::null();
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
                ptr::null()
            };
            if id.is_null() {
                break 'next;
            }
            entry.name = (*id).name;
            let same = find_if_wrap_iter(vector::begin_mut(names), vector::end_mut(names), {
                let entry = &raw const entry;
                move |other: *const PrivateName| eq((*other).name, (*entry).name)
            });
            if eq_wrap_iter(same, vector::end_mut(names)) {
                vector::push_back_copy_5(names, &raw const entry);
            } else if sub_wrap_iter_ptr_ptr(same, vector::begin_mut(names)) as usize >= inner {
                // The other accessor of a pair.
                (*same.arrow()).readable = (*same.arrow()).readable || entry.readable;
                (*same.arrow()).writable = (*same.arrow()).writable || entry.writable;
            }
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
}

#[cfg(feature = "redline")]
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
        let mut child: *mut Node = ptr::null_mut();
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
                        vector::push_back_copy(&raw mut (*ret).labels, (*(*labeled).label).name);
                        if !(*labeled).body.is_null()
                            && (*labeled).body as *mut Node == child
                            && is_loop_kind((*(*labeled).body).base.kind)
                        {
                            vector::push_back_copy(&raw mut (*ret).loop_labels, (*(*labeled).label).name);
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
            vector::clear(&raw mut (*ret).labels);
            vector::clear(&raw mut (*ret).loop_labels);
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
/// property of a namespace (`Temporal.PlainDate`, `Intl.Locale`), or UNKNOWN.
pub unsafe fn namespaced_constructor_type(ns: string_view, name: string_view) -> JsType {
    if eq(ns, string_view::of(c"Intl")) {
        return if eq(name, string_view::of(c"Locale")) { js_type::INTL_LOCALE } else { js_type::UNKNOWN };
    }
    if !eq(ns, string_view::of(c"Temporal")) {
        return js_type::UNKNOWN;
    }
    for entry in rt::each_in(NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL.p()) {
        if eq((*entry).name, name) {
            return (*entry).type_;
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

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn guess_type(e: *const Expression) -> JsType {
        if e.is_null() {
            return js_type::UNKNOWN;
        }
        match (*e).base.kind {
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
                let mut name = (*Node::cast::<Identifier>(e as *const Node)).name;
                if eq(name, string_view::of(c"undefined")) {
                    return js_type::NULLISH;
                }
                if eq(name, string_view::of(c"NaN")) || eq(name, string_view::of(c"Infinity")) {
                    return js_type::NUMBER;
                }
                js_type::UNKNOWN
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast::<UnaryExpression>(e as *const Node);
                match (*u).op {
                    UnaryOp::Not | UnaryOp::Delete => js_type::BOOLEAN,
                    UnaryOp::Typeof => js_type::STRING,
                    UnaryOp::Void => js_type::NULLISH,
                    UnaryOp::Minus | UnaryOp::Plus | UnaryOp::BitNot => {
                        if matches!((*u).op, UnaryOp::Plus) {
                            js_type::NUMBER
                        } else if Self::guess_type((*u).argument) == js_type::BIGINT {
                            js_type::BIGINT
                        } else {
                            js_type::NUMBER
                        }
                    }
                }
            }
            NodeKind::UpdateExpression => js_type::NUMBER,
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
                    | BinaryOp::Instanceof => js_type::BOOLEAN,
                    BinaryOp::Add => {
                        let l = Self::guess_type((*b).left);
                        let r = Self::guess_type((*b).right);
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
                        if Self::guess_type((*b).left) == js_type::BIGINT {
                            js_type::BIGINT
                        } else {
                            js_type::NUMBER
                        }
                    }
                }
            }
            NodeKind::LogicalExpression => {
                let l = Node::cast::<LogicalExpression>(e as *const Node);
                let a = Self::guess_type((*l).left);
                let b = Self::guess_type((*l).right);
                if a == b { a } else { js_type::UNKNOWN }
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast::<ConditionalExpression>(e as *const Node);
                let a = Self::guess_type((*c).consequent);
                let b = Self::guess_type((*c).alternate);
                if a == b { a } else { js_type::UNKNOWN }
            }
            NodeKind::AssignmentExpression => {
                Self::guess_type((*Node::cast::<AssignmentExpression>(e as *const Node)).right)
            }
            NodeKind::SequenceExpression => {
                let s = Node::cast::<SequenceExpression>(e as *const Node);
                if vector::empty(&raw const (*s).expressions) {
                    js_type::UNKNOWN
                } else {
                    Self::guess_type(*vector::back(&raw const (*s).expressions))
                }
            }
            NodeKind::AwaitExpression => js_type::UNKNOWN,
            NodeKind::NewExpression => {
                let n = Node::cast::<NewExpression>(e as *const Node);
                let callee = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*n).callee as *mut Node);
                if callee.is_null() {
                    let mut ns = string_view::new();
                    let mut member = string_view::new();
                    if namespace_path((*n).callee, &raw mut ns, &raw mut member) {
                        let type_ = namespaced_constructor_type(ns, member);
                        if type_ != js_type::UNKNOWN {
                            return type_;
                        }
                    }
                    return js_type::OBJECT;
                }
                let mut name = (*callee).name;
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
                if name.size() > 5 && name.ends_with_str(c"Array".as_ptr()) {
                    // Uint8Array, Float64Array, ...
                    return js_type::TYPED_ARRAY;
                }
                if name.size() > 5 && name.ends_with_str(c"Error".as_ptr()) {
                    return js_type::ERROR;
                }
                js_type::OBJECT
            }
            NodeKind::CallExpression => {
                let c = Node::cast::<CallExpression>(e as *const Node);
                let callee = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    let mut name = (*callee).name;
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
                            if !eq((*property).name, string_view::of(c"compare")) {
                                let type_ = namespaced_constructor_type(ns, name);
                                if type_ != js_type::UNKNOWN {
                                    return type_;
                                }
                            }
                        }
                    }
                    if object.is_null() || property.is_null() || (*member).computed {
                        return js_type::UNKNOWN;
                    }
                    let o = (*object).name;
                    let p = (*property).name;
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

    pub unsafe fn guess_type_binding(this: *mut Self, binding: *const Binding) -> JsType {
        match (*binding).kind {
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
        if (*binding).declaration.is_null() {
            return js_type::UNKNOWN;
        }
        let declarator = Node::as_mut::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration);
        if !declarator.is_null() {
            if (*declarator).target != (*binding).identifier as *mut Expression {
                return js_type::UNKNOWN;
            }
            return Self::guess_type((*declarator).init);
        }
        js_type::UNKNOWN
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<*mut Binding, allocator<*mut Binding>>,
                range = ScopeAnalysis::visible_at(Self::scopes(this), node, /* initialized_only= */ true)
            );
            for binding in rt::values(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
                vector::push_back_move_3(ret, &mut Self::to_variable(this, binding));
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                vector<*mut Binding, allocator<*mut Binding>>,
                range = ScopeAnalysis::visible_in(analysis, (*slot).owner, position, /* initialized_only= */ true)
            );
            for binding in rt::values(vector::begin_mut(range).__i, vector::end_mut(range).__i) {
                vector::push_back_move_3(ret, &mut Self::to_variable(this, binding));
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
            let mut begin = vector::begin(nodes);
            let end = vector::end(nodes);
            while !eq_wrap_iter_wrap_iter(begin, end) {
                let root = *begin.deref() as *const Node;
                if (*root).start <= (*n).start && (*n).end <= (*root).end {
                    return true;
                }
                __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
            }
            false
        };
        *ret = vector::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetBinding_2, seen = FlatHashSetBinding_2::new());
        for root in rt::values(vector::begin(nodes).__i, vector::end(nodes).__i) {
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
                    vector::begin_mut(&raw mut (*binding).declarations).__i,
                    vector::end_mut(&raw mut (*binding).declarations).__i,
                ) {
                    if !inside(&raw const (*declaration).base.base) {
                        return true;
                    }
                }
                for reference in rt::values(
                    vector::begin_mut(&raw mut (*binding).references).__i,
                    vector::end_mut(&raw mut (*binding).references).__i,
                ) {
                    if !inside(&raw const (*reference).base.base) {
                        vector::push_back_copy(ret, binding);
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
        *ret = vector::new();
        let _result = rt::guard(ret);
        for v in rt::each(vector::begin(candidates).__i, vector::end(candidates).__i) {
            if (*v).type_ == type_ {
                vector::push_back_copy_5(ret, v);
            }
        }
        core::mem::forget(_result);
    }
}

// --- facts about variables ---------------------------------------------------

/// The parameters of the function or class constructor that `binding`
/// declares, or nullptr if `binding` does not declare one.
#[cfg(feature = "redline")]
pub unsafe fn declared_parameters(
    binding: *const Binding,
) -> *const vector<*mut Expression, allocator<*mut Expression>> {
    let mut declaration = (*binding).declaration as *const Node;
    if declaration.is_null() {
        return ptr::null();
    }
    let mut body: *const ClassBody = ptr::null();
    let declarator = Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target != (*binding).identifier as *mut Expression || (*declarator).init.is_null() {
            return ptr::null();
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
        body = (*((cls as *const u8).add(size_of::<Statement>()) as *const ClassData)).body;
    } else {
        let cls_expr = Node::as_::<ClassExpression, { ClassExpression::KIND as u8 }>(declaration);
        if !cls_expr.is_null() {
            body = (*((cls_expr as *const u8).add(size_of::<Expression>()) as *const ClassData)).body;
        }
    }
    if body.is_null() {
        return ptr::null();
    }
    let mut begin = vector::begin(&raw const (*body).members);
    let end = vector::end(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter(begin, end) {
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

#[cfg(feature = "redline")]
pub static DECLARED_PARAMETERS_NONE: rt::Const<vector<*mut Expression, allocator<*mut Expression>>> =
    rt::Const::new(rt::zeroed());

/// Adds to `info` the parameter types of the function or class that
/// `binding` names. These are the types of the arguments of its first call
/// or `new` in the tree. Generated code calls a function with arguments of
/// its parameter types, and the call stays in the program.
#[cfg(feature = "redline")]
pub unsafe fn derive_parameters(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    let params = declared_parameters(binding);
    if params.is_null() || vector::empty(params) {
        return;
    }
    for reference in rt::values(
        vector::begin(&raw const (*binding).references).__i,
        vector::end(&raw const (*binding).references).__i,
    ) {
        let parent = Builder::parent_of(builder, &raw mut (*reference).base.base);
        let mut args: *const vector<*mut Expression, allocator<*mut Expression>> = ptr::null();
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
        while i < vector::size(params) {
            let mut type_ = js_type::UNKNOWN;
            if i < vector::size(args) && !(**vector::index(args, i)).base.is::<{ SpreadElement::KIND as u8 }>() {
                let arg = *vector::index(args, i) as *const Expression;
                let mut arg_binding: *const Binding = ptr::null();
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
            vector::push_back_copy(&raw mut (*info).parameters, type_);
            i += 1;
        }
        return;
    }
}

// The derivations of the different fields are separate functions, so that
// changes of one field do not touch the code of the other fields.

/// Adds to `info` the property keys of the value of `binding`.
#[cfg(feature = "redline")]
pub unsafe fn derive_keys(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    derive_known_keys(builder, binding, &raw mut (*info).keys);
}

#[cfg(feature = "redline")]
impl Builder {
    /// The entry of `name` in binding_info, derived from the tree if new.
    pub unsafe fn info_entry(this: *mut Self, name: string_view) -> *mut BindingInfo {
        let it = UnorderedMapBindingInfo::find_mut_3(&raw mut (*this).binding_info, &raw const name);
        if !unordered_map::eq(it, UnorderedMapBindingInfo::end_mut(&raw mut (*this).binding_info)) {
            return &raw mut (*it.arrow()).second;
        }
        // Derive the facts once, for the first binding with this name.
        rt::scoped!(BindingInfo, info = BindingInfo::new());
        let range = ScopeAnalysis::bindings(Self::scopes(this));
        let mut begin = vector::begin(range);
        let end = vector::end(range);
        while !eq_wrap_iter_wrap_iter(begin, end) {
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
        if vector::empty(&raw const (*info).parameters) && vector::empty(&raw const (*info).keys) {
            return ptr::null();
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
        raw_hash_set_2::insert_with_last(
            &raw mut (*this).used_names.base,
            raw_hash_set_2::begin::<string_view>(names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>),
            raw_hash_set_2::end::<string_view>(names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>),
        );
        (*this).used_names_valid = true;
    }

    // --- names ----------------------------------------------------------------

    /// A name of the form <prefix><n> unused anywhere in the program.
    pub unsafe fn fresh_name(this: *mut Self, prefix: string_view) -> string_view {
        Self::ensure_used_names(this);
        rt::scoped!(string, key = string::with_string_view(prefix, rt::zeroed!(allocator<i8>)));
        let counter = UnorderedMapI32String::index_copy_2(&raw mut (*this).name_counters, &raw const key);
        loop {
            let mut candidate = rt::room!(string);
            {
                rt::temp!(t, string);
                to_string(t.p(), {
                    let v = *counter;
                    *counter = v.wrapping_add(1);
                    v
                });
                add_copy_string(&raw mut candidate, &raw const key, t.live());
            }
            let _candidate = rt::guard(&raw mut candidate);
            if !raw_hash_set_2::contains_string(&raw const (*this).used_names.base, &raw const candidate) {
                let interned = Tree::intern((*this).tree, string::to_basic_string_view(&raw const candidate));
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(&raw mut (*this).used_names.base, interned);
                return interned;
            }
        }
    }

    /// Marks `names` as taken for fresh_name() (e.g. the names of a splice
    /// donor). The views may point anywhere; they are copied into the tree.
    pub unsafe fn reserve_names(this: *mut Self, names: *const FlatHashSetStringView) {
        Self::ensure_used_names(this);
        let mut begin =
            raw_hash_set_2::begin::<string_view>(names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>);
        let end = raw_hash_set_2::end::<string_view>(names as *const raw_hash_set_2<FlatHashSetPolicy<string_view>>);
        while ne_const_iterator(&raw const begin, &raw const end) {
            let name = *raw_hash_set_const_iterator::deref::<string_view>(&raw const begin);
            if !raw_hash_set_2::contains::<_, string_view, (), (), (), StringHash>(
                &raw const (*this).used_names.base,
                &raw const name,
            ) {
                raw_hash_set_2::<FlatHashSetPolicy<string_view>>::insert(
                    &raw mut (*this).used_names.base,
                    Tree::intern((*this).tree, name),
                );
            }
            raw_hash_set_const_iterator::inc(&raw mut begin);
        }
    }
}

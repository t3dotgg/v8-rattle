// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/builder.cc, experimental/redline/core/builder.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::fast::scope::BindingKind;
use crate::lib::unordered_map;
use crate::lib::algorithm::find_if_ptr___wrap_iter_3;
use crate::lib::functional::function_3;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter, eq_wrap_iter_wrap_iter, sub_wrap_iter_ptr_ptr___wrap_iter};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::unordered_map::{UnorderedMapBindingInfo, UnorderedMapI32String};
use crate::lib::vector::{VectorJsType, VectorKnownKeyAllocator, VectorPrivateNameAllocator, VectorStringViewAllocator};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetPolicy, FlatHashSetPolicyStringView};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetConstIteratorStringView, ne_const_iterator_2, raw_hash_set,
};
use crate::third_party::libc__::src::src::string::to_string;
#[cfg(feature = "redline")]
use crate::experimental::redline::commands::shell_command;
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
    CallExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, FunctionData, FunctionDeclaration, FunctionExpression,
    Identifier, LabeledStatement, LogicalExpression, MemberExpression, MethodDefinition, MethodKind, NewExpression,
    Node, NodeKind, ObjectExpression, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    SequenceExpression, SpreadElement, Statement, StaticBlock, SwitchCase, TaggedTemplateExpression, UnaryExpression,
    UnaryOp, VariableDeclarator, as_class_data, as_function_data, for_each_child, walk,
};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::scope::{Binding, ScopeAnalysis};
#[cfg(feature = "redline")]
use crate::experimental::redline::fast::tree::Tree;
#[cfg(feature = "redline")]
use crate::lib::memory::UniquePtrScopeAnalysis;
#[cfg(feature = "redline")]
use crate::lib::vector::{
    VectorBinding, VectorBuilderSlotAllocator, VectorExpressionPtrAllocator, VectorIdentifier, VectorMemberSlot,
    VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorVariableAllocator,
};
#[cfg(feature = "redline")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{FlatHashSetBinding_2, FlatHashSetStringView};
#[cfg(feature = "v8")]
use crate::experimental::redline::commands::selftest_selection;
#[cfg(feature = "v8")]
use crate::src::copies::lib::string::add_string_string;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::StringHash;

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
    pub const fn js_type(number: u8) -> Self {
        if !matches!(number, 0..=36) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Variable {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub type_: JsType,
    /// nullptr for globals/builtins
    pub binding: *mut Binding,
    pub is_constant: bool,
}

#[cfg(feature = "redline")]
impl Variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            type_: JsType::Unknown,
            binding: std::ptr::null_mut::<Binding>(),
            is_constant: false,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).binding = (*p1).binding;
        (*this).is_constant = (*p1).is_constant;
        this
    }
}

#[cfg(feature = "redline")]
impl AssignMove<*mut Variable, (), ()> for Variable {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { Variable::assign_move(this, p1) }
}

/// A property key that a value has, with what is known about its value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct KnownKey {
    pub name: basic_string_view<i8, CharTraitsI8>,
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
    pub parameters: VectorJsType,
    /// Property keys that the value has.
    pub keys: VectorKnownKeyAllocator,
}

impl BindingInfo {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new() -> Self { Self { parameters: VectorJsType::new(), keys: VectorKnownKeyAllocator::new() } }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            parameters: VectorJsType::new_move(&raw mut (*p1).parameters),
            keys: VectorKnownKeyAllocator::new_move(&raw mut (*p1).keys),
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorKnownKeyAllocator::destroy(&raw mut (*this).keys);
        VectorJsType::destroy(&raw mut (*this).parameters);
    }
}

#[cfg(feature = "redline")]
impl Destroy<(), (), (), 0, 0, 0> for BindingInfo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BindingInfo::destroy(this) }
}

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
    pub name: basic_string_view<i8, CharTraitsI8>,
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
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            is_static: false,
            readable: true,
            writable: true,
            callable: false,
            outer: false,
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).is_static = (*p1).is_static;
        (*this).readable = (*p1).readable;
        (*this).writable = (*p1).writable;
        (*this).callable = (*p1).callable;
        (*this).outer = (*p1).outer;
        this
    }
}

impl AssignMove<*mut PrivateName, (), ()> for PrivateName {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { PrivateName::assign_move(this, p1) }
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
    pub scopes: UniquePtrScopeAnalysis,
    /// Parent of each node, indexed by Node::id (nullptr for the root and for
    /// nodes created after the map was built).
    pub parents: VectorNodePtrAllocator,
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
    pub list: *mut VectorStatementPtrAllocator,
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
        if (*this).index < VectorStatementPtrAllocator::size((*this).list) {
            *VectorStatementPtrAllocator::index((*this).list, (*this).index)
        } else {
            std::ptr::null_mut::<Statement>()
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
    pub labels: VectorStringViewAllocator,
    /// The enclosing labels that name a loop: `continue L` needs one.
    pub loop_labels: VectorStringViewAllocator,
    /// In a static method, static field initializer or static block: `this`
    /// is the class.
    pub static_member: bool,
    /// In a method, field initializer or static block of a class, not of an
    /// object literal: `this` is an instance or (static_member) the class.
    pub class_this: bool,
    /// The private names of the enclosing classes, innermost first.
    pub private_names: VectorPrivateNameAllocator,
}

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
    pub unsafe fn new() -> Self {
        Self {
            list: std::ptr::null_mut::<VectorStatementPtrAllocator>(),
            index: 0,
            owner: std::ptr::null_mut::<Node>(),
        }
    }
}

impl BuilderContext {
    #[cfg(feature = "redline")]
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
            labels: VectorStringViewAllocator::new(),
            loop_labels: VectorStringViewAllocator::new(),
            static_member: false,
            class_this: false,
            private_names: VectorPrivateNameAllocator::new(),
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            strict: (*p1).strict,
            in_function: (*p1).in_function,
            in_async: (*p1).in_async,
            in_generator: (*p1).in_generator,
            in_loop: (*p1).in_loop,
            in_switch: (*p1).in_switch,
            in_method: (*p1).in_method,
            in_constructor: (*p1).in_constructor,
            has_super_class: (*p1).has_super_class,
            in_static_block: (*p1).in_static_block,
            in_class_field: (*p1).in_class_field,
            has_this: (*p1).has_this,
            has_arguments: (*p1).has_arguments,
            labels: VectorStringViewAllocator::new_move(&raw mut (*p1).labels),
            loop_labels: VectorStringViewAllocator::new_move(&raw mut (*p1).loop_labels),
            static_member: (*p1).static_member,
            class_this: (*p1).class_this,
            private_names: VectorPrivateNameAllocator::new_move(&raw mut (*p1).private_names),
        }
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        VectorStringViewAllocator::construct_copy(&raw mut (*this).labels, &raw const (*p1).labels);
        VectorStringViewAllocator::construct_copy(&raw mut (*this).loop_labels, &raw const (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        VectorPrivateNameAllocator::construct_copy_vector_4::<21>(
            &raw mut (*this).private_names,
            &raw const (*p1).private_names,
        );
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        VectorStringViewAllocator::assign_x(&raw mut (*this).labels, &raw const (*p1).labels);
        VectorStringViewAllocator::assign_x(&raw mut (*this).loop_labels, &raw const (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        VectorPrivateNameAllocator::assign_x_vector_4::<21>(
            &raw mut (*this).private_names,
            &raw const (*p1).private_names,
        );
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).strict = (*p1).strict;
        (*this).in_function = (*p1).in_function;
        (*this).in_async = (*p1).in_async;
        (*this).in_generator = (*p1).in_generator;
        (*this).in_loop = (*p1).in_loop;
        (*this).in_switch = (*p1).in_switch;
        (*this).in_method = (*p1).in_method;
        (*this).in_constructor = (*p1).in_constructor;
        (*this).has_super_class = (*p1).has_super_class;
        (*this).in_static_block = (*p1).in_static_block;
        (*this).in_class_field = (*p1).in_class_field;
        (*this).has_this = (*p1).has_this;
        (*this).has_arguments = (*p1).has_arguments;
        VectorStringViewAllocator::assign_move(&raw mut (*this).labels, &raw mut (*p1).labels);
        VectorStringViewAllocator::assign_move(&raw mut (*this).loop_labels, &raw mut (*p1).loop_labels);
        (*this).static_member = (*p1).static_member;
        (*this).class_this = (*p1).class_this;
        VectorPrivateNameAllocator::assign_move(&raw mut (*this).private_names, &raw mut (*p1).private_names);
        this
    }

    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorPrivateNameAllocator::destroy(&raw mut (*this).private_names);
        VectorStringViewAllocator::destroy(&raw mut (*this).loop_labels);
        VectorStringViewAllocator::destroy(&raw mut (*this).labels);
    }
}

#[cfg(feature = "redline")]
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

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn construct(this: *mut Self, tree: *mut Tree, rng: *mut Random) {
        (*this).tree = tree;
        (*this).rng = rng;
        (*this).scopes = UniquePtrScopeAnalysis::new();
        (*this).parents = VectorNodePtrAllocator::new();
        (*this).parents_valid = false;
        (*this).used_names = FlatHashSetStringView::new_2();
        (*this).used_names_valid = false;
        (*this).name_counters = UnorderedMapI32String::new();
        (*this).binding_info = UnorderedMapBindingInfo::new();
    }

    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapBindingInfo::destroy_2(&raw mut (*this).binding_info);
        UnorderedMapI32String::destroy_6(&raw mut (*this).name_counters);
        FlatHashSetStringView::destroy_4::<16>(&raw mut (*this).used_names);
        VectorNodePtrAllocator::destroy(&raw mut (*this).parents);
        UniquePtrScopeAnalysis::destroy_2::<()>(&raw mut (*this).scopes);
    }

    /// Must be called after every structural edit done outside the Builder's
    /// own primitives.
    pub unsafe fn invalidate(this: *mut Self) {
        UniquePtrScopeAnalysis::reset::<()>(&raw mut (*this).scopes, std::ptr::null_mut::<ScopeAnalysis>());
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
pub unsafe fn renumber(node: *mut Node, mut counter: *mut i32) {
    let v = *counter;
    *counter = v.wrapping_add(1);
    (*node).start = v;
    for_each_child::<RenumberClosure>(node, &mut RenumberClosure { counter: &raw mut counter });
    let v_2 = *counter;
    *counter = v_2.wrapping_add(1);
    (*node).end = v_2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RenumberClosure {
    pub counter: *mut *mut i32,
}

impl RenumberClosure {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) { renumber(child, *(*this).counter); }
}

#[cfg(feature = "redline")]
impl shell_command::Call for RenumberClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { RenumberClosure::call(this, child) }
}

#[cfg(feature = "redline")]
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
        UniquePtrScopeAnalysis::assign_move_unique_ptr_move(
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
        VectorNodePtrAllocator::assign_usize(
            &raw mut (*this).parents,
            Tree::id_limit((*this).tree) as usize,
            &std::ptr::null_mut::<Node>(),
        );
        walk::<BuilderBuildParentMapClosure, BuilderBuildParentMapClosure>(
            Tree::root((*this).tree) as *mut Node,
            &mut BuilderBuildParentMapClosure { this_: this },
        );
        (*this).parents_valid = true;
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderBuildParentMapClosure {
    pub this_: *mut Builder,
}

#[cfg(feature = "redline")]
impl BuilderBuildParentMapClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, mut node: *mut Node) -> bool {
        for_each_child::<BuilderBuildParentMapClosure_2>(
            node,
            &mut BuilderBuildParentMapClosure_2 { this_: (*this).this_, node: &raw mut node },
        );
        true
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderBuildParentMapClosure_2 {
    pub this_: *mut Builder,
    pub node: *mut *mut Node,
}

#[cfg(feature = "redline")]
impl BuilderBuildParentMapClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        if (*child).id as usize >= VectorNodePtrAllocator::size(&raw const (*(*this).this_).parents) {
            VectorNodePtrAllocator::resize_with_x(
                &raw mut (*(*this).this_).parents,
                (*child).id.wrapping_add(1) as usize,
                &std::ptr::null_mut::<Node>(),
            );
        }
        *VectorNodePtrAllocator::index(&raw mut (*(*this).this_).parents, (*child).id as usize) = *(*this).node;
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call_2 for BuilderBuildParentMapClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { BuilderBuildParentMapClosure::call(this, node) }
}

#[cfg(feature = "redline")]
impl shell_command::Call for BuilderBuildParentMapClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { BuilderBuildParentMapClosure_2::call(this, child) }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn parent_of(this: *mut Self, node: *mut Node) -> *mut Node {
        if !(*this).parents_valid {
            Self::build_parent_map(this);
        }
        if ((*node).id as usize) < VectorNodePtrAllocator::size(&raw const (*this).parents) {
            *VectorNodePtrAllocator::index(&raw mut (*this).parents, (*node).id as usize)
        } else {
            std::ptr::null_mut::<Node>()
        }
    }

    // --- statement lists ---------------------------------------------------------

    pub unsafe fn leading_directives(list: *const VectorStatementPtrAllocator) -> i32 {
        let mut n: i32 = 0;
        for s in rt::values(
            VectorStatementPtrAllocator::begin_const(list).__i,
            VectorStatementPtrAllocator::end_const(list).__i,
        ) {
            let e = Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(s as *mut Node);
            if e.is_null() || !(*e).is_directive {
                break;
            }
            n = n.wrapping_add(1);
        }
        n
    }

    pub unsafe fn for_each_statement_list<F: Copy>(this: *mut Self, f: *mut F)
    where
        F: Call_3,
    {
        walk::<ForEachStatementListClosure<F>, ForEachStatementListClosure<F>>(
            Tree::root((*this).tree) as *mut Node,
            &mut ForEachStatementListClosure::<F> { f },
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachStatementListClosure<F> {
    pub f: *mut F,
}

impl<F: Copy> ForEachStatementListClosure<F> {
    #[cfg(feature = "redline")]
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool
    where
        F: Call_3,
    {
        match (*node).kind {
            NodeKind::Program => {
                <F as Call_3>::call((*this).f, &raw mut (*Node::cast::<Program>(node)).body, node);
            }
            NodeKind::BlockStatement => {
                <F as Call_3>::call((*this).f, &raw mut (*Node::cast::<BlockStatement>(node)).body, node);
            }
            NodeKind::SwitchCase => {
                <F as Call_3>::call((*this).f, &raw mut (*Node::cast::<SwitchCase>(node)).consequent, node);
            }
            NodeKind::StaticBlock => {
                <F as Call_3>::call((*this).f, &raw mut (*Node::cast::<StaticBlock>(node)).body, node);
            }
            _ => {}
        }
        true
    }
}

#[cfg(feature = "redline")]
impl<F: Copy> selftest_selection::Call_2 for ForEachStatementListClosure<F>
where
    F: Call_3,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { ForEachStatementListClosure::<F>::call(this, node) }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Every insertion point (after directive prologues).
    pub unsafe fn insertion_slots(ret: *mut VectorBuilderSlotAllocator, this: *mut Self) {
        *ret = VectorBuilderSlotAllocator::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list::<InsertionSlotsClosure>(this, &mut InsertionSlotsClosure { slots: ret });
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InsertionSlotsClosure {
    pub slots: *mut VectorBuilderSlotAllocator,
}

#[cfg(feature = "redline")]
impl InsertionSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        let first = Builder::leading_directives(list) as usize;
        let mut i = first;
        while i <= VectorStatementPtrAllocator::size(list) {
            VectorBuilderSlotAllocator::push_back_move_move_2(
                (*this).slots,
                &mut BuilderSlot { list, index: i, owner },
            );
            i = i.wrapping_add(1);
        }
    }
}

#[cfg(feature = "redline")]
pub trait Call_3: Sized {
    unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node);
}

#[cfg(feature = "redline")]
impl Call_3 for InsertionSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        InsertionSlotsClosure::call(this, list, owner)
    }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Every existing statement position.
    pub unsafe fn statement_slots(ret: *mut VectorBuilderSlotAllocator, this: *mut Self) {
        *ret = VectorBuilderSlotAllocator::new();
        let _slots = rt::guard(ret);
        Self::for_each_statement_list::<StatementSlotsClosure>(this, &mut StatementSlotsClosure { slots: ret });
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatementSlotsClosure {
    pub slots: *mut VectorBuilderSlotAllocator,
}

#[cfg(feature = "redline")]
impl StatementSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        let first = Builder::leading_directives(list) as usize;
        let mut i = first;
        while i < VectorStatementPtrAllocator::size(list) {
            VectorBuilderSlotAllocator::push_back_move_move_2(
                (*this).slots,
                &mut BuilderSlot { list, index: i, owner },
            );
            i += 1;
        }
    }
}

#[cfg(feature = "redline")]
impl Call_3 for StatementSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        StatementSlotsClosure::call(this, list, owner)
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn random_insertion_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(VectorBuilderSlotAllocator, slots = Self::insertion_slots(this));
        if VectorBuilderSlotAllocator::empty(slots) {
            return BuilderSlot {
                list: &raw mut (*Tree::root((*this).tree)).body,
                index: 0,
                owner: Tree::root((*this).tree) as *mut Node,
            };
        }
        *Random::pick_ref::<BuilderSlot>((*this).rng, slots)
    }

    pub unsafe fn random_statement_slot(this: *mut Self) -> BuilderSlot {
        rt::object!(VectorBuilderSlotAllocator, slots = Self::statement_slots(this));
        if VectorBuilderSlotAllocator::empty(slots) {
            return BuilderSlot {
                list: std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        *Random::pick_ref::<BuilderSlot>((*this).rng, slots)
    }

    /// The slot holding `statement`, if it sits in a statement list.
    pub unsafe fn slot_of(this: *mut Self, mut statement: *mut Statement) -> BuilderSlot {
        let mut result = BuilderSlot::new();
        Self::for_each_statement_list::<SlotOfClosure>(
            this,
            &mut SlotOfClosure { result: &raw mut result, statement: &raw mut statement },
        );
        result
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotOfClosure {
    pub result: *mut BuilderSlot,
    pub statement: *mut *mut Statement,
}

#[cfg(feature = "redline")]
impl SlotOfClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        if BuilderSlot::valid((*this).result) {
            return;
        }
        let mut i: usize = 0;
        while i < VectorStatementPtrAllocator::size(list) {
            if *VectorStatementPtrAllocator::index(list, i) == *(*this).statement {
                *(*this).result = BuilderSlot { list, index: i, owner };
                return;
            }
            i += 1;
        }
    }
}

#[cfg(feature = "redline")]
impl Call_3 for SlotOfClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, list: *mut VectorStatementPtrAllocator, owner: *mut Node) {
        SlotOfClosure::call(this, list, owner)
    }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn anchor_node_for(this: *mut Self, slot: *const BuilderSlot, position: *mut i32) -> *mut Node {
        // Code inserted at `slot` sees what the previous statement sees (or what
        // the owner sees for the first position).
        let anchor: *mut Node = if (*slot).index > 0 {
            *VectorStatementPtrAllocator::index((*slot).list, (*slot).index.wrapping_sub(1)) as *mut Node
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
        VectorStatementPtrAllocator::insert(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                VectorStatementPtrAllocator::begin((*slot).list).add((*slot).index as isize),
            ),
            &raw const statement,
        );
        Self::invalidate(this);
    }

    pub unsafe fn insert_all(
        this: *mut Self,
        slot: *const BuilderSlot,
        statements: *const VectorStatementPtrAllocator,
    ) {
        let mut cursor = *slot;
        for statement in rt::values(
            VectorStatementPtrAllocator::begin_const(statements).__i,
            VectorStatementPtrAllocator::end_const(statements).__i,
        ) {
            Self::insert(this, &raw const cursor, statement);
            cursor.index = cursor.index.wrapping_add(1);
        }
    }

    pub unsafe fn remove(this: *mut Self, slot: *const BuilderSlot) -> *mut Statement {
        if !BuilderSlot::valid(slot) || (*slot).index >= VectorStatementPtrAllocator::size((*slot).list) {
            return std::ptr::null_mut::<Statement>();
        }
        let removed = *VectorStatementPtrAllocator::index((*slot).list, (*slot).index);
        VectorStatementPtrAllocator::erase_ptr___wrap_iter(
            (*slot).list,
            __wrap_iter::<*const *mut Statement>::from_ptr(
                VectorStatementPtrAllocator::begin((*slot).list).add((*slot).index as isize),
            ),
        );
        Self::invalidate(this);
        removed
    }

    /// Replaces `old_node` with `new_node` wherever it is referenced from its
    /// parent. Returns false if `old_node` has no parent.
    pub unsafe fn replace(this: *mut Self, mut old_node: *mut Node, mut new_node: *mut Node) -> bool {
        let parent = Self::parent_of(this, old_node);
        if parent.is_null() {
            return false;
        }
        let mut replaced = false;
        for_each_child_slot::<ReplaceClosure>(
            parent,
            &mut ReplaceClosure {
                old_node: &raw mut old_node,
                new_node: &raw mut new_node,
                replaced: &raw mut replaced,
            },
        );
        if replaced {
            if (*old_node).start >= 0 {
                anchor(new_node, (*old_node).start);
            }
            Self::invalidate(this);
        }
        replaced
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplaceClosure {
    pub old_node: *mut *mut Node,
    pub new_node: *mut *mut Node,
    pub replaced: *mut bool,
}

#[cfg(feature = "redline")]
impl ReplaceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if *slot == *(*this).old_node {
            *slot = *(*this).new_node;
            *(*this).replaced = true;
        }
    }
}

#[cfg(feature = "redline")]
pub trait Call_2: Sized {
    unsafe fn call(this: *const Self, slot: *mut *mut Node);
}

#[cfg(feature = "redline")]
impl Call_2 for ReplaceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut *mut Node) { ReplaceClosure::call(this, slot) }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Replaces a single-statement body (if/loop body) by a block so that more
    /// statements can be inserted next to it. Returns the slot of the original
    /// statement inside the new block.
    pub unsafe fn blockify(this: *mut Self, statement: *mut Statement) -> BuilderSlot {
        let block = Node::as_::<BlockStatement, { BlockStatement::KIND as u8 }>(statement as *mut Node);
        if !block.is_null() {
            return BuilderSlot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base };
        }
        let existing = Self::slot_of(this, statement);
        if BuilderSlot::valid(&raw const existing) {
            return existing;
        }
        let block: *mut BlockStatement = {
            let mut t = rt::room!([*mut Statement; 1]);
            rt::temp!(t_2, VectorStatementPtrAllocator);
            ast_builder::block((*this).tree, {
                VectorStatementPtrAllocator::construct_from_initializer_list(
                    t_2.p(),
                    initializer_list::<*mut Statement> {
                        __begin: {
                            t = [statement];
                            &raw const t
                        } as *const *mut Statement,
                        __size: 1,
                    },
                );
                t_2.live()
            })
        };
        (*block).base.base.start = (*statement).base.start;
        (*block).base.base.end = (*statement).base.end;
        if !Self::replace(this, statement as *mut Node, &raw mut (*block).base.base) {
            return BuilderSlot {
                list: std::ptr::null_mut::<VectorStatementPtrAllocator>(),
                index: 0,
                owner: std::ptr::null_mut::<Node>(),
            };
        }
        BuilderSlot { list: &raw mut (*block).body, index: 0, owner: &raw mut (*block).base.base }
    }

    // --- member lists ------------------------------------------------------------

    /// Every position in class bodies and object literals.
    pub unsafe fn member_slots(ret: *mut VectorMemberSlot, this: *mut Self) {
        *ret = VectorMemberSlot::new();
        let _slots = rt::guard(ret);
        walk::<MemberSlotsClosure, MemberSlotsClosure>(
            Tree::root((*this).tree) as *mut Node,
            &mut MemberSlotsClosure { slots: ret },
        );
        core::mem::forget(_slots);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberSlotsClosure {
    pub slots: *mut VectorMemberSlot,
}

#[cfg(feature = "redline")]
impl MemberSlotsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        let body = Node::as_::<ClassBody, { ClassBody::KIND as u8 }>(node);
        let size: usize = if !body.is_null() {
            VectorNodePtrAllocator::size(&raw const (*body).members)
        } else {
            let object = Node::as_::<ObjectExpression, { ObjectExpression::KIND as u8 }>(node);
            if !object.is_null() { VectorNodePtrAllocator::size(&raw const (*object).properties) } else { return true }
        };
        let mut i: usize = 0;
        while i <= size {
            VectorMemberSlot::push_back_move_move((*this).slots, MemberSlot { owner: node, index: i });
            i = i.wrapping_add(1);
        }
        true
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call_2 for MemberSlotsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { MemberSlotsClosure::call(this, node) }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Inserts `member` (a class element, or a property of an object literal)
    /// at `slot` and invalidates analyses.
    pub unsafe fn insert_member(this: *mut Self, slot: *const MemberSlot, member: *mut Node) {
        let list: *mut VectorNodePtrAllocator = if (*(*slot).owner).is::<{ ClassBody::KIND as u8 }>() {
            &raw mut (*Node::cast::<ClassBody>((*slot).owner)).members
        } else {
            &raw mut (*Node::cast::<ObjectExpression>((*slot).owner)).properties
        };
        // The new member sees what its predecessor sees.
        let position: i32 = if (*slot).index > 0 {
            (**VectorNodePtrAllocator::index(list, (*slot).index.wrapping_sub(1))).end
        } else {
            (*(*slot).owner).start
        };
        anchor(member, if position < 0 { 0 } else { position });
        VectorNodePtrAllocator::insert(
            list,
            __wrap_iter::<*const *mut Node>::from_ptr(VectorNodePtrAllocator::begin(list).add((*slot).index as isize)),
            &raw const member,
        );
        Self::invalidate(this);
    }

    // --- node queries ---------------------------------------------------------

    // --- node queries ------------------------------------------------------------

    pub unsafe fn collect(ret: *mut VectorNodePtrAllocator, this: *mut Self, pred: *const function_3<*mut Node>) {
        *ret = VectorNodePtrAllocator::new();
        let _result = rt::guard(ret);
        walk::<CollectClosure, CollectClosure>(
            Tree::root((*this).tree) as *mut Node,
            &mut CollectClosure { pred, result: ret },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CollectClosure {
    pub pred: *const function_3<*mut Node>,
    pub result: *mut VectorNodePtrAllocator,
}

#[cfg(feature = "redline")]
impl CollectClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        if <function_3<*mut Node>>::call((*this).pred, node) {
            VectorNodePtrAllocator::push_back((*this).result, node);
        }
        true
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call_2 for CollectClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { CollectClosure::call(this, node) }
}

#[cfg(feature = "redline")]
impl Builder {
    pub unsafe fn random_node(this: *mut Self, pred: *const function_3<*mut Node>) -> *mut Node {
        rt::object!(VectorNodePtrAllocator, nodes = Self::collect(this, pred));
        if VectorNodePtrAllocator::empty(nodes) {
            return std::ptr::null_mut::<Node>();
        }
        *Random::pick_ref::<*mut Node>((*this).rng, nodes)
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
                if (*Node::cast::<AssignmentExpression>(parent)).left as *mut Node == node {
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
                if (*Node::cast::<ForInStatement>(parent)).left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::ForOfStatement => {
                if (*Node::cast::<ForOfStatement>(parent)).left == node {
                    return ExpressionRole::Target;
                }
                ExpressionRole::Value
            }
            NodeKind::MemberExpression => {
                let m = Node::cast::<MemberExpression>(parent);
                if (*m).property as *mut Node == node && !(*m).computed {
                    return ExpressionRole::NotReplaceable;
                }
                if (*m).object as *mut Node == node && matches!((*node).kind, NodeKind::Super) {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::Property => {
                let p = Node::cast::<Property>(parent);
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
                    (*Node::cast::<MethodDefinition>(parent)).key
                } else {
                    (*Node::cast::<PropertyDefinition>(parent)).key
                };
                let computed: bool = if matches!((*parent).kind, NodeKind::MethodDefinition) {
                    (*Node::cast::<MethodDefinition>(parent)).computed
                } else {
                    (*Node::cast::<PropertyDefinition>(parent)).computed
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
                if (*Node::cast::<VariableDeclarator>(parent)).target as *mut Node == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => {
                let fn_ = as_function_data(parent) as *const FunctionData;
                if &raw mut (*(*fn_).name).base.base == node {
                    return ExpressionRole::NotReplaceable;
                }
                for param in rt::values(
                    VectorExpressionPtrAllocator::begin_const(&raw const (*fn_).params).__i,
                    VectorExpressionPtrAllocator::end_const(&raw const (*fn_).params).__i,
                ) {
                    if param as *mut Node == node {
                        return ExpressionRole::NotReplaceable;
                    }
                }
                // concise arrow body
                ExpressionRole::Value
            }
            NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                if &raw mut (*(*as_class_data(parent)).name).base.base == node {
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
                if &raw mut (*(*Node::cast::<TaggedTemplateExpression>(parent)).quasi).base.base == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::ChainExpression | NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement => {
                ExpressionRole::NotReplaceable
            }
            NodeKind::AssignmentPattern => {
                if (*Node::cast::<AssignmentPattern>(parent)).left as *mut Node == node {
                    return ExpressionRole::NotReplaceable;
                }
                ExpressionRole::Value
            }
            NodeKind::CallExpression => {
                if (*Node::cast::<CallExpression>(parent)).callee as *mut Node == node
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
    pub unsafe fn value_expressions(ret: *mut VectorExpressionPtrAllocator, this: *mut Self) {
        *ret = VectorExpressionPtrAllocator::new();
        let _result = rt::guard(ret);
        walk::<ValueExpressionsClosure, ValueExpressionsClosure>(
            Tree::root((*this).tree) as *mut Node,
            &mut ValueExpressionsClosure { this_: this, result: ret },
        );
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueExpressionsClosure {
    pub this_: *mut Builder,
    pub result: *mut VectorExpressionPtrAllocator,
}

#[cfg(feature = "redline")]
impl ValueExpressionsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        if (*node).is_expression() && matches!(Builder::role_of((*this).this_, node), ExpressionRole::Value) {
            VectorExpressionPtrAllocator::push_back_move_move((*this).result, Node::cast::<Expression>(node));
        }
        true
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call_2 for ValueExpressionsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { ValueExpressionsClosure::call(this, node) }
}

#[cfg(feature = "redline")]
impl Builder {
    /// The nearest enclosing statement of `node`.
    pub unsafe fn enclosing_statement(this: *mut Self, node: *mut Node) -> *mut Statement {
        let mut n = node;
        while !n.is_null() {
            if (*n).is_statement() {
                return Node::cast::<Statement>(n);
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
pub unsafe fn add_private_names(body: *const ClassBody, outer: bool, names: *mut VectorPrivateNameAllocator) {
    let inner = VectorPrivateNameAllocator::size(names);
    let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*body).members);
    let end = VectorNodePtrAllocator::end_const(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        'next: {
            let member = *begin.deref() as *const Node;
            let mut key: *const Expression = std::ptr::null::<Expression>();
            let mut entry = PrivateName::new();
            entry.outer = outer;
            let field = Node::as_const::<PropertyDefinition, { PropertyDefinition::KIND as u8 }>(member);
            if !field.is_null() {
                key = (*field).key;
                entry.is_static = (*field).is_static;
            } else {
                let method = Node::as_const::<MethodDefinition, { MethodDefinition::KIND as u8 }>(member);
                if !method.is_null() {
                    key = (*method).key;
                    entry.is_static = (*method).is_static;
                    entry.readable = !matches!((*method).method_kind, MethodKind::Set);
                    entry.writable = matches!((*method).method_kind, MethodKind::Set);
                    entry.callable = matches!((*method).method_kind, MethodKind::Method);
                }
            }
            let id: *const PrivateIdentifier = if !key.is_null() {
                Node::as_const::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>(key as *const Node)
            } else {
                std::ptr::null::<PrivateIdentifier>()
            };
            if id.is_null() {
                break 'next;
            }
            entry.name = (*id).name;
            let same = find_if_ptr___wrap_iter_3::<PrivateName, AddPrivateNamesClosure>(
                VectorPrivateNameAllocator::begin(names),
                VectorPrivateNameAllocator::end(names),
                AddPrivateNamesClosure { entry: &raw mut entry },
            );
            if eq_wrap_iter::<PrivateName>(same, VectorPrivateNameAllocator::end(names)) {
                VectorPrivateNameAllocator::push_back_5(names, &raw const entry);
            } else if sub_wrap_iter_ptr_ptr___wrap_iter::<PrivateName>(same, VectorPrivateNameAllocator::begin(names))
                as usize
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddPrivateNamesClosure {
    pub entry: *mut PrivateName,
}

impl AddPrivateNamesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, other: *const PrivateName) -> bool {
        eq((*other).name, (*(*this).entry).name)
    }
}

pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, handler: *const T) -> bool;
}

impl Call<PrivateName> for AddPrivateNamesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, other: *const PrivateName) -> bool { AddPrivateNamesClosure::call(this, other) }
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
        let mut child: *mut Node = std::ptr::null_mut::<Node>();
        let mut n = node;
        while !n.is_null() {
            match (*n).kind {
                NodeKind::Program => {
                    if !code_boundary {
                        (*ret).strict = (*ret).strict || (*Node::cast::<Program>(n)).strict;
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
                        let labeled = Node::cast::<LabeledStatement>(n);
                        VectorStringViewAllocator::push_back(&raw mut (*ret).labels, (*(*labeled).label).name);
                        if !(*labeled).body.is_null()
                            && (*labeled).body as *mut Node == child
                            && is_loop_kind((*(*labeled).body).base.kind)
                        {
                            VectorStringViewAllocator::push_back(&raw mut (*ret).loop_labels, (*(*labeled).label).name);
                        }
                    }
                }
                NodeKind::FunctionDeclaration
                | NodeKind::FunctionExpression
                | NodeKind::ArrowFunctionExpression => 'switch: {
                    if n == node {
                        break 'switch;
                    }
                    let fn_ = as_function_data(n) as *const FunctionData;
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
                            let m = Node::as_::<MethodDefinition, { MethodDefinition::KIND as u8 }>(parent);
                            if !m.is_null() {
                                if (*m).value as *mut Node == n {
                                    (*ret).in_method = true;
                                    (*ret).in_constructor = matches!((*m).method_kind, MethodKind::Constructor);
                                    (*ret).static_member = (*m).is_static;
                                    (*ret).class_this = true;
                                }
                            } else {
                                let p = Node::as_::<Property, { Property::KIND as u8 }>(parent);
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
                    if !code_boundary && child == (*Node::cast::<PropertyDefinition>(n)).value as *mut Node {
                        (*ret).in_class_field = true;
                        (*ret).in_method = true; // super.x is allowed in field initializers
                        (*ret).strict = true;
                        (*ret).in_function = false;
                        (*ret).static_member = (*Node::cast::<PropertyDefinition>(n)).is_static;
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
                    add_private_names(Node::cast::<ClassBody>(n), inner_class_seen, &raw mut (*ret).private_names);
                    inner_class_seen = true;
                }
                NodeKind::ClassDeclaration | NodeKind::ClassExpression => {
                    (*ret).strict = true;
                    if (*ret).in_method && !class_resolved {
                        (*ret).has_super_class = !(*as_class_data(n)).super_class.is_null();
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
            VectorStringViewAllocator::clear(&raw mut (*ret).labels);
            VectorStringViewAllocator::clear(&raw mut (*ret).loop_labels);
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
pub unsafe fn namespaced_constructor_type(
    ns: basic_string_view<i8, CharTraitsI8>,
    name: basic_string_view<i8, CharTraitsI8>,
) -> JsType {
    if eq(
        ns,
        basic_string_view::<i8, CharTraitsI8> { __data: c"Intl".as_ptr(), __size: 4, _of: std::marker::PhantomData },
    ) {
        return if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Locale".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            JsType::IntlLocale
        } else {
            JsType::Unknown
        };
    }
    if !eq(
        ns,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"Temporal".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
    ) {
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
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub type_: JsType,
}

pub static NAMESPACED_CONSTRUCTOR_TYPE_TEMPORAL: rt::Const<[NamespacedConstructorTypeStruct; 8]> = rt::Const::new([
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Instant".as_ptr(),
            __size: 7,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalInstant,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"Duration".as_ptr(),
            __size: 8,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalDuration,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"PlainDate".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalPlainDate,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"PlainTime".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalPlainTime,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"PlainDateTime".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalPlainDateTime,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"PlainYearMonth".as_ptr(),
            __size: 14,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalPlainYearMonth,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"PlainMonthDay".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalPlainMonthDay,
    },
    NamespacedConstructorTypeStruct {
        name: basic_string_view::<i8, CharTraitsI8> {
            __data: c"ZonedDateTime".as_ptr(),
            __size: 13,
            _of: std::marker::PhantomData,
        },
        type_: JsType::TemporalZonedDateTime,
    },
]);

/// `Ns.Name` as two identifiers, or false.
#[cfg(feature = "redline")]
pub unsafe fn namespace_path(
    e: *const Expression,
    ns: *mut basic_string_view<i8, CharTraitsI8>,
    name: *mut basic_string_view<i8, CharTraitsI8>,
) -> bool {
    let member = Node::as_const::<MemberExpression, { MemberExpression::KIND as u8 }>(e as *const Node);
    if member.is_null() || (*member).computed {
        return false;
    }
    let object = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).object as *mut Node);
    let property = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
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
                let mut name = (*Node::cast_const::<Identifier>(e as *const Node)).name;
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"undefined".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Nullish;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"NaN".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ) || eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Infinity".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Number;
                }
                JsType::Unknown
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast_const::<UnaryExpression>(e as *const Node);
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
                let b = Node::cast_const::<BinaryExpression>(e as *const Node);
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
                let l = Node::cast_const::<LogicalExpression>(e as *const Node);
                let a = Self::guess_type((*l).left);
                let b = Self::guess_type((*l).right);
                if a == b { a } else { JsType::Unknown }
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast_const::<ConditionalExpression>(e as *const Node);
                let a = Self::guess_type((*c).consequent);
                let b = Self::guess_type((*c).alternate);
                if a == b { a } else { JsType::Unknown }
            }
            NodeKind::AssignmentExpression => {
                Self::guess_type((*Node::cast_const::<AssignmentExpression>(e as *const Node)).right)
            }
            NodeKind::SequenceExpression => {
                let s = Node::cast_const::<SequenceExpression>(e as *const Node);
                if VectorExpressionPtrAllocator::empty(&raw const (*s).expressions) {
                    JsType::Unknown
                } else {
                    Self::guess_type(*VectorExpressionPtrAllocator::back_const(&raw const (*s).expressions))
                }
            }
            NodeKind::AwaitExpression => JsType::Unknown,
            NodeKind::NewExpression => {
                let n = Node::cast_const::<NewExpression>(e as *const Node);
                let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*n).callee as *mut Node);
                if callee.is_null() {
                    let mut ns = basic_string_view::<i8, CharTraitsI8>::new();
                    let mut member = basic_string_view::<i8, CharTraitsI8>::new();
                    if namespace_path((*n).callee, &raw mut ns, &raw mut member) {
                        let type_ = namespaced_constructor_type(ns, member);
                        if !matches!(type_, JsType::Unknown) {
                            return type_;
                        }
                    }
                    return JsType::Object;
                }
                let mut name = (*callee).name;
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Array".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Array;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Map".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Map;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Set;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WeakMap".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::WeakMap;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WeakSet".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::WeakSet;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WeakRef".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::WeakRef;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"FinalizationRegistry".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::FinalizationRegistry;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DisposableStack".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::DisposableStack;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"AsyncDisposableStack".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::AsyncDisposableStack;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DataView".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::DataView;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Promise".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Promise;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"RegExp".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::RegExp;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Date".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Date;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ArrayBuffer".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::ArrayBuffer;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"SharedArrayBuffer".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::SharedArrayBuffer;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"String".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return JsType::Object;
                }
                if eq(
                    name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Number".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                ) {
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
                let c = Node::cast_const::<CallExpression>(e as *const Node);
                let callee = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*c).callee as *mut Node);
                if !callee.is_null() {
                    let mut name = (*callee).name;
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"String".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::String;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Number".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) || eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"parseInt".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) || eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"parseFloat".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Number;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Boolean".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Boolean;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"BigInt".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::BigInt;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Symbol".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Symbol;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Array".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Array;
                    }
                    if eq(
                        name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Object".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Object;
                    }
                    return JsType::Unknown;
                }
                let mut member =
                    Node::as_::<MemberExpression, { MemberExpression::KIND as u8 }>((*c).callee as *mut Node);
                if !member.is_null() {
                    let object = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).object as *mut Node);
                    let property = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*member).property as *mut Node);
                    if !property.is_null() && !(*member).computed && object.is_null() {
                        // Static factories of namespaced types: Temporal.PlainDate.from(..),
                        // Temporal.now.instant().
                        let mut ns = basic_string_view::<i8, CharTraitsI8>::new();
                        let mut name = basic_string_view::<i8, CharTraitsI8>::new();
                        if namespace_path((*member).object, &raw mut ns, &raw mut name) {
                            if eq(
                                ns,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Temporal".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                            ) && eq(
                                name,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"Now".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                            ) {
                                let p = (*property).name;
                                return if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"instant".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::TemporalInstant
                                } else if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"plainDateISO".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::TemporalPlainDate
                                } else if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"plainTimeISO".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::TemporalPlainTime
                                } else if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"plainDateTimeISO".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::TemporalPlainDateTime
                                } else if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"zonedDateTimeISO".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::TemporalZonedDateTime
                                } else if eq(
                                    p,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"timeZoneId".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ) {
                                    JsType::String
                                } else {
                                    JsType::Unknown
                                };
                            }
                            if !eq(
                                (*property).name,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"compare".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                            ) {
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
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Math".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Number;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"JSON".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return if eq(
                            p,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"stringify".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            JsType::String
                        } else {
                            JsType::Unknown
                        };
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Object".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        if eq(
                            p,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"keys".as_ptr(),
                                __size: 4,
                                _of: std::marker::PhantomData,
                            },
                        ) || eq(
                            p,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"values".as_ptr(),
                                __size: 6,
                                _of: std::marker::PhantomData,
                            },
                        ) || eq(
                            p,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"entries".as_ptr(),
                                __size: 7,
                                _of: std::marker::PhantomData,
                            },
                        ) || eq(
                            p,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"getOwnPropertyNames".as_ptr(),
                                __size: 19,
                                _of: std::marker::PhantomData,
                            },
                        ) {
                            return JsType::Array;
                        }
                        return JsType::Object;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Array".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Array;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"String".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::String;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Number".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Number;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Reflect".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) && eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ownKeys".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Array;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Promise".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        return JsType::Promise;
                    }
                    if eq(
                        o,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"Iterator".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) && !eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"prototype".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    ) {
                        // Iterator.from, concat, zip, zipKeyed
                        return JsType::Iterator;
                    }
                    if eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"keys".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    ) || eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"values".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    ) || eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"entries".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    ) || eq(
                        p,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"matchAll".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                    ) {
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
        let declarator = Node::as_::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>((*binding).declaration);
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
    pub unsafe fn visible_at(ret: *mut VectorVariableAllocator, this: *mut Self, node: *mut Node) {
        *ret = VectorVariableAllocator::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                VectorBinding,
                range = ScopeAnalysis::visible_at(Self::scopes(this), node, /* initialized_only= */ true)
            );
            for binding in rt::values(VectorBinding::begin(range).__i, VectorBinding::end(range).__i) {
                VectorVariableAllocator::push_back_move_move_2(ret, &mut Self::to_variable(this, binding));
            }
        }
        core::mem::forget(_result);
    }

    pub unsafe fn visible_at_slot(ret: *mut VectorVariableAllocator, this: *mut Self, slot: *const BuilderSlot) {
        // The analysis renumbers positions; compute the slot position afterwards.
        let analysis = Self::scopes(this);
        let mut position: i32 = 0;
        Self::anchor_node_for(this, slot, &raw mut position);
        *ret = VectorVariableAllocator::new();
        let _result = rt::guard(ret);
        {
            rt::object!(
                VectorBinding,
                range = ScopeAnalysis::visible_in(analysis, (*slot).owner, position, /* initialized_only= */ true)
            );
            for binding in rt::values(VectorBinding::begin(range).__i, VectorBinding::end(range).__i) {
                VectorVariableAllocator::push_back_move_move_2(ret, &mut Self::to_variable(this, binding));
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
        ret: *mut VectorBinding,
        this: *mut Self,
        nodes: *const VectorNodePtrAllocator,
        mut block_scoped_only: bool,
    ) {
        let analysis = Self::scopes(this); // renumbers positions first
        let mut inside = BuilderEscapingBindingsClosure_2 { nodes };
        *ret = VectorBinding::new();
        let _result = rt::guard(ret);
        rt::scoped!(FlatHashSetBinding_2, seen = FlatHashSetBinding_2::new());
        for root in
            rt::values(VectorNodePtrAllocator::begin_const(nodes).__i, VectorNodePtrAllocator::end_const(nodes).__i)
        {
            walk::<BuilderEscapingBindingsClosure, BuilderEscapingBindingsClosure>(
                root,
                &mut BuilderEscapingBindingsClosure {
                    analysis,
                    seen: &raw mut seen,
                    block_scoped_only: &raw mut block_scoped_only,
                    inside: &raw mut inside,
                    result: ret,
                },
            );
        }
        core::mem::forget(_result);
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderEscapingBindingsClosure_2 {
    pub nodes: *const VectorNodePtrAllocator,
}

#[cfg(feature = "redline")]
impl BuilderEscapingBindingsClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *const Node) -> bool {
        let mut begin = VectorNodePtrAllocator::begin_const((*this).nodes);
        let end = VectorNodePtrAllocator::end_const((*this).nodes);
        while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
            let root = *begin.deref() as *const Node;
            if (*root).start <= (*n).start && (*n).end <= (*root).end {
                return true;
            }
            __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
        }
        false
    }
}

#[cfg(feature = "redline")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuilderEscapingBindingsClosure {
    pub analysis: *mut ScopeAnalysis,
    pub seen: *mut FlatHashSetBinding_2,
    pub block_scoped_only: *mut bool,
    pub inside: *mut BuilderEscapingBindingsClosure_2,
    pub result: *mut VectorBinding,
}

#[cfg(feature = "redline")]
impl BuilderEscapingBindingsClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut Node) -> bool {
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(n);
        if id.is_null() || !ScopeAnalysis::is_declaration((*this).analysis, id) {
            return true;
        }
        let binding = ScopeAnalysis::binding_of((*this).analysis, id);
        if binding.is_null()
            || !raw_hash_set::<FlatHashSetPolicy<*mut Binding>>::insert_2(
                (*this).seen as *mut raw_hash_set<FlatHashSetPolicy<*mut Binding>>,
                binding,
            )
            .second
        {
            return true;
        }
        if *(*this).block_scoped_only && matches!((*binding).kind, BindingKind::Var) {
            return true;
        }
        // Also declared elsewhere (`var x; ... var x;`): nothing is lost.
        for declaration in rt::values(
            VectorIdentifier::begin(&raw mut (*binding).declarations).__i,
            VectorIdentifier::end(&raw mut (*binding).declarations).__i,
        ) {
            if !BuilderEscapingBindingsClosure_2::call((*this).inside, &raw const (*declaration).base.base) {
                return true;
            }
        }
        for reference in rt::values(
            VectorIdentifier::begin(&raw mut (*binding).references).__i,
            VectorIdentifier::end(&raw mut (*binding).references).__i,
        ) {
            if !BuilderEscapingBindingsClosure_2::call((*this).inside, &raw const (*reference).base.base) {
                VectorBinding::push_back((*this).result, binding);
                break;
            }
        }
        true
    }
}

#[cfg(feature = "redline")]
impl selftest_selection::Call_2 for BuilderEscapingBindingsClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, n: *mut Node) -> bool { BuilderEscapingBindingsClosure::call(this, n) }
}

#[cfg(feature = "redline")]
impl Builder {
    /// Variables of (roughly) the given type among `candidates`.
    pub unsafe fn of_type(
        ret: *mut VectorVariableAllocator,
        candidates: *const VectorVariableAllocator,
        type_: JsType,
    ) {
        *ret = VectorVariableAllocator::new();
        let _result = rt::guard(ret);
        for v in rt::each(
            VectorVariableAllocator::begin_const(candidates).__i,
            VectorVariableAllocator::end_const(candidates).__i,
        ) {
            if (*v).type_ == type_ {
                VectorVariableAllocator::push_back_5(ret, v);
            }
        }
        core::mem::forget(_result);
    }
}

// --- facts about variables ---------------------------------------------------

/// The parameters of the function or class constructor that `binding`
/// declares, or nullptr if `binding` does not declare one.
#[cfg(feature = "redline")]
pub unsafe fn declared_parameters(binding: *const Binding) -> *const VectorExpressionPtrAllocator {
    let mut declaration = (*binding).declaration as *const Node;
    if declaration.is_null() {
        return std::ptr::null::<VectorExpressionPtrAllocator>();
    }
    let mut body: *const ClassBody = std::ptr::null::<ClassBody>();
    let declarator = Node::as_const::<VariableDeclarator, { VariableDeclarator::KIND as u8 }>(declaration);
    if !declarator.is_null() {
        if (*declarator).target != (*binding).identifier as *mut Expression || (*declarator).init.is_null() {
            return std::ptr::null::<VectorExpressionPtrAllocator>();
        }
        declaration = (*declarator).init as *const Node;
    }
    let fn_ = Node::as_const::<FunctionDeclaration, { FunctionDeclaration::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_function_data.params;
    }
    let fn_ = Node::as_const::<FunctionExpression, { FunctionExpression::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_function_data.params;
    }
    let fn_ = Node::as_const::<ArrowFunctionExpression, { ArrowFunctionExpression::KIND as u8 }>(declaration);
    if !fn_.is_null() {
        return &raw const (*fn_).base_function_data.params;
    }
    let cls = Node::as_const::<ClassDeclaration, { ClassDeclaration::KIND as u8 }>(declaration);
    if !cls.is_null() {
        body = (*cls).base_class_data.body;
    } else {
        let cls_expr = Node::as_const::<ClassExpression, { ClassExpression::KIND as u8 }>(declaration);
        if !cls_expr.is_null() {
            body = (*cls_expr).base_class_data.body;
        }
    }
    if body.is_null() {
        return std::ptr::null::<VectorExpressionPtrAllocator>();
    }
    let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*body).members);
    let end = VectorNodePtrAllocator::end_const(&raw const (*body).members);
    while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
        let member = *begin.deref() as *const Node;
        let method = Node::as_const::<MethodDefinition, { MethodDefinition::KIND as u8 }>(member);
        if !method.is_null() && matches!((*method).method_kind, MethodKind::Constructor) && !(*method).value.is_null() {
            return &raw const (*(*method).value).base_function_data.params;
        }
        __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
    }
    // the implicit constructor
    DECLARED_PARAMETERS_NONE.p()
}

#[cfg(feature = "redline")]
pub static DECLARED_PARAMETERS_NONE: rt::Const<VectorExpressionPtrAllocator> = rt::Const::new(rt::zeroed());

/// Adds to `info` the parameter types of the function or class that
/// `binding` names. These are the types of the arguments of its first call
/// or `new` in the tree. Generated code calls a function with arguments of
/// its parameter types, and the call stays in the program.
#[cfg(feature = "redline")]
pub unsafe fn derive_parameters(builder: *mut Builder, binding: *const Binding, info: *mut BindingInfo) {
    let params = declared_parameters(binding);
    if params.is_null() || VectorExpressionPtrAllocator::empty(params) {
        return;
    }
    for reference in rt::values(
        VectorIdentifier::begin_const(&raw const (*binding).references).__i,
        VectorIdentifier::end_const(&raw const (*binding).references).__i,
    ) {
        let parent = Builder::parent_of(builder, &raw mut (*reference).base.base);
        let mut args: *const VectorExpressionPtrAllocator = std::ptr::null::<VectorExpressionPtrAllocator>();
        if parent.is_null() {
            continue;
        }
        let call = Node::as_::<CallExpression, { CallExpression::KIND as u8 }>(parent);
        if !call.is_null() && (*call).callee == reference as *mut Expression {
            args = &raw const (*call).arguments;
        } else {
            let construct = Node::as_::<NewExpression, { NewExpression::KIND as u8 }>(parent);
            if !construct.is_null() && (*construct).callee == reference as *mut Expression {
                args = &raw const (*construct).arguments;
            }
        }
        if args.is_null() {
            continue;
        }
        let mut i: usize = 0;
        while i < VectorExpressionPtrAllocator::size(params) {
            let mut type_ = JsType::Unknown;
            if i < VectorExpressionPtrAllocator::size(args)
                && !(**VectorExpressionPtrAllocator::index_const(args, i)).base.is::<{ SpreadElement::KIND as u8 }>()
            {
                let arg = *VectorExpressionPtrAllocator::index_const(args, i) as *const Expression;
                let mut arg_binding: *const Binding = std::ptr::null::<Binding>();
                let id = Node::as_const::<Identifier, { Identifier::KIND as u8 }>(arg as *const Node);
                if !id.is_null() {
                    arg_binding = ScopeAnalysis::binding_of(Builder::scopes(builder), id);
                }
                type_ = if !arg_binding.is_null() {
                    Builder::guess_type_binding(builder, arg_binding)
                } else {
                    Builder::guess_type(arg)
                };
            }
            VectorJsType::push_back_3(&raw mut (*info).parameters, type_);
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
    pub unsafe fn info_entry(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut BindingInfo {
        let it = UnorderedMapBindingInfo::find(&raw mut (*this).binding_info, &raw const name);
        if !unordered_map::eq::<basic_string_view<i8, CharTraitsI8>, BindingInfo>(
            it,
            UnorderedMapBindingInfo::end(&raw mut (*this).binding_info),
        ) {
            return &raw mut (*it.arrow()).second;
        }
        // Derive the facts once, for the first binding with this name.
        rt::scoped!(BindingInfo, info = BindingInfo::new());
        let range = ScopeAnalysis::bindings(Self::scopes(this));
        let mut begin = VectorBinding::begin_const(range);
        let end = VectorBinding::end_const(range);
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
    pub unsafe fn record_info(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut BindingInfo {
        Self::info_entry(this, name)
    }

    /// The facts about the variable `name`, or nullptr if nothing is known. If
    /// no generator recorded facts for `name`, this function derives them
    /// from the tree once, for the first binding with this name.
    pub unsafe fn info_of(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> *const BindingInfo {
        let info = Self::info_entry(this, name) as *const BindingInfo;
        if VectorJsType::empty(&raw const (*info).parameters) && VectorKnownKeyAllocator::empty(&raw const (*info).keys)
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
        raw_hash_set::<FlatHashSetPolicyStringView>::insert_with_last::<RawHashSetConstIteratorStringView>(
            &raw mut (*this).used_names.base,
            raw_hash_set::<FlatHashSetPolicyStringView>::begin_const::<basic_string_view<i8, CharTraitsI8>>(
                names as *const raw_hash_set<FlatHashSetPolicyStringView>,
            ),
            raw_hash_set::<FlatHashSetPolicyStringView>::end_const::<basic_string_view<i8, CharTraitsI8>>(
                names as *const raw_hash_set<FlatHashSetPolicyStringView>,
            ),
        );
        (*this).used_names_valid = true;
    }

    // --- names ----------------------------------------------------------------

    /// A name of the form <prefix><n> unused anywhere in the program.
    pub unsafe fn fresh_name(
        this: *mut Self,
        prefix: basic_string_view<i8, CharTraitsI8>,
    ) -> basic_string_view<i8, CharTraitsI8> {
        Self::ensure_used_names(this);
        rt::object!(basic_string<i8>, key = <basic_string<i8>>::construct_with_t(prefix, rt::zeroed!(allocator<i8>)));
        let counter = UnorderedMapI32String::index(&raw mut (*this).name_counters, key);
        loop {
            let mut candidate = rt::room!(basic_string<i8>);
            {
                rt::temp!(t, basic_string<i8>);
                to_string(t.p(), {
                    let v = *counter;
                    *counter = v.wrapping_add(1);
                    v
                });
                add_string_string(&raw mut candidate, key, t.live());
            }
            let _candidate = rt::guard(&raw mut candidate);
            if !raw_hash_set::<FlatHashSetPolicyStringView>::contains_string(
                &raw const (*this).used_names.base,
                &raw const candidate,
            ) {
                let interned = Tree::intern((*this).tree, <basic_string<i8>>::to_string_view(&raw const candidate));
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(&raw mut (*this).used_names.base, interned);
                return interned;
            }
        }
    }

    /// Marks `names` as taken for fresh_name() (e.g. the names of a splice
    /// donor). The views may point anywhere; they are copied into the tree.
    pub unsafe fn reserve_names(this: *mut Self, names: *const FlatHashSetStringView) {
        Self::ensure_used_names(this);
        let mut begin = raw_hash_set::<FlatHashSetPolicyStringView>::begin_const::<basic_string_view<i8, CharTraitsI8>>(
            names as *const raw_hash_set<FlatHashSetPolicyStringView>,
        );
        let end = raw_hash_set::<FlatHashSetPolicyStringView>::end_const::<basic_string_view<i8, CharTraitsI8>>(
            names as *const raw_hash_set<FlatHashSetPolicyStringView>,
        );
        while ne_const_iterator_2::<FlatHashSetPolicyStringView, basic_string_view<i8, CharTraitsI8>>(
            &raw const begin,
            &raw const end,
        ) {
            let name = *RawHashSetConstIteratorStringView::deref_string_view(&raw const begin);
            if !raw_hash_set::<FlatHashSetPolicyStringView>::contains::<
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                basic_string_view<i8, CharTraitsI8>,
                FlatHashSetPolicyStringView,
                StringHash,
            >(&raw const (*this).used_names.base, &raw const name)
            {
                raw_hash_set::<FlatHashSetPolicyStringView>::insert_2(
                    &raw mut (*this).used_names.base,
                    Tree::intern((*this).tree, name),
                );
            }
            RawHashSetConstIteratorStringView::inc(&raw mut begin);
        }
    }
}

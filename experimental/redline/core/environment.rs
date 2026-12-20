// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment.cc, experimental/redline/core/environment.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy, New};
use crate::experimental::redline::base::json_parser::{ConstructCopy, JsonValue};
use crate::experimental::redline::core_::builder::JsType;
use crate::lib::deque::deque;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::memory::{UniquePtrEnvironment, allocator};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::utility::PairStringViewBasicStringViewStringView;
use crate::lib::vector::{
    VectorArgSpec, VectorBuiltinFunction, VectorBuiltinGlobalAllocator, VectorBuiltinGlobalPtrAllocator,
    VectorBuiltinType, VectorDiscoveredApi, VectorDiscoveredMember, VectorDiscoveredSignatureEntry, VectorEnumList,
    VectorF64Allocator, VectorJsonValue, VectorNativeFunction, VectorOptionKey, VectorOptionsBag,
    VectorStringViewAllocator, VectorStringViewPairAllocatorStringView,
};

/// What a parameter of a builtin needs beyond its coarse JsType. The CodeGen
/// helper argument_for() uses a visible variable of the kind or makes a new
/// value of the kind.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArgKind {
    /// any value
    Any,
    /// a value of the coarse type `type`
    Value,
    /// an integer: small, a boundary or an interesting value
    Integer,
    /// an index into the receiver: mostly small, not negative
    Index,
    /// a size or a count: mostly small, not negative
    Length,
    /// an integer from `min` to `max`
    Range,
    /// an iterable with elements of the type `type`
    Iterable,
    /// a function that takes `min` parameters
    Callback,
    /// an options bag: the keys of Environment::Options(`name`)
    Options,
    /// one of the strings of Environment::Enum(`name`)
    Enum,
    /// an object of the builtin type `type`
    Instance,
}

/// One parameter of a builtin function, method or constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgSpec {
    pub kind: ArgKind,
    pub type_: JsType,
    pub min: i32,
    pub max: i32,
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// the caller can stop before this parameter
    pub optional: bool,
    /// the parameter takes 0 or more values
    pub rest: bool,
}

impl ArgSpec {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            kind: ArgKind::Any,
            type_: JsType::Unknown,
            min: 0,
            max: 0,
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            optional: false,
            rest: false,
        }
    }
}

// Shorthands for the parameter lists of the model.

#[inline]
pub unsafe fn make(kind: ArgKind, type_: JsType) -> ArgSpec {
    let mut a = ArgSpec::new();
    a.kind = kind;
    a.type_ = type_;
    a
}

#[inline]
pub unsafe fn any() -> ArgSpec { ArgSpec::new() }

#[inline]
pub unsafe fn of(type_: JsType) -> ArgSpec { make(ArgKind::Value, type_) }

#[inline]
pub unsafe fn int() -> ArgSpec { make(ArgKind::Integer, JsType::Number) }

#[inline]
pub unsafe fn index() -> ArgSpec { make(ArgKind::Index, JsType::Number) }

#[inline]
pub unsafe fn length() -> ArgSpec { make(ArgKind::Length, JsType::Number) }

#[inline]
pub unsafe fn range(min: i32, max: i32) -> ArgSpec {
    let mut a = make(ArgKind::Range, JsType::Number);
    a.min = min;
    a.max = max;
    a
}

#[inline]
pub unsafe fn iterable(element: JsType) -> ArgSpec { make(ArgKind::Iterable, element) }

#[inline]
pub unsafe fn callback(arity: i32) -> ArgSpec {
    let mut a = make(ArgKind::Callback, JsType::Function);
    a.min = arity;
    a
}

#[inline]
pub unsafe fn options(bag: basic_string_view<i8, CharTraitsI8>) -> ArgSpec {
    let mut a = make(ArgKind::Options, JsType::Object);
    a.name = bag;
    a
}

#[inline]
pub unsafe fn enum_(list: basic_string_view<i8, CharTraitsI8>) -> ArgSpec {
    let mut a = make(ArgKind::Enum, JsType::String);
    a.name = list;
    a
}

#[inline]
pub unsafe fn instance(type_: JsType) -> ArgSpec { make(ArgKind::Instance, type_) }

#[inline]
pub unsafe fn opt(mut a: ArgSpec) -> ArgSpec {
    a.optional = true;
    a
}

#[inline]
pub unsafe fn rest(mut a: ArgSpec) -> ArgSpec {
    a.optional = true;
    a.rest = true;
    a
}

/// A method or function: name, arity range and result type guess.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinFunction {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub min_args: i32,
    pub max_args: i32,
    pub result: JsType,
    /// Argument type hints (kUnknown = anything), at most 3 used.
    pub args: [JsType; 3],
    /// All the parameters, if the model knows them (see ArgSpec). Empty if the
    /// model knows only the arity and the hints above.
    pub params: span<ArgSpec, *const ArgSpec>,
}

impl BuiltinFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            min_args: 0,
            max_args: 0,
            result: JsType::Unknown,
            args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
            params: span::<ArgSpec, *const ArgSpec>::new(),
        }
    }
}

/// Methods and properties available on values of a given coarse type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinType {
    pub type_: JsType,
    pub methods: VectorBuiltinFunction,
    pub properties: VectorStringViewAllocator,
    /// The properties that a store changes: data properties, not the getters
    /// of the prototype. Empty if the model does not know them.
    pub writable: VectorStringViewAllocator,
}

impl BuiltinType {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            type_: (*p1).type_,
            methods: VectorBuiltinFunction::new_move(&raw mut (*p1).methods),
            properties: VectorStringViewAllocator::new_move(&raw mut (*p1).properties),
            writable: VectorStringViewAllocator::new_move(&raw mut (*p1).writable),
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).type_ = (*p1).type_;
        VectorBuiltinFunction::construct_copy(&raw mut (*this).methods, &raw const (*p1).methods);
        VectorStringViewAllocator::construct_copy(&raw mut (*this).properties, &raw const (*p1).properties);
        VectorStringViewAllocator::construct_copy(&raw mut (*this).writable, &raw const (*p1).writable);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).type_ = (*p1).type_;
        VectorBuiltinFunction::assign_x(&raw mut (*this).methods, &raw const (*p1).methods);
        VectorStringViewAllocator::assign_x(&raw mut (*this).properties, &raw const (*p1).properties);
        VectorStringViewAllocator::assign_x(&raw mut (*this).writable, &raw const (*p1).writable);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringViewAllocator::destroy(&raw mut (*this).writable);
        VectorStringViewAllocator::destroy(&raw mut (*this).properties);
        VectorBuiltinFunction::destroy(&raw mut (*this).methods);
    }
}

impl New<*mut BuiltinType, false, (), (), (), false> for BuiltinType {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { BuiltinType::new_move(p1) }
}

impl ConstructCopy<*const BuiltinType, 0, (), (), (), (), (), (), (), (), (), (), 0> for BuiltinType {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BuiltinType::construct_copy(this, p1) }
}

impl AssignMove<*const BuiltinType, (), ()> for BuiltinType {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { BuiltinType::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BuiltinType::destroy(this) }
}

impl rt::Destroy for BuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinType) { BuiltinType::destroy(this) }
}

/// A global binding: constructor (Array, Map, ...), namespace (Math, JSON)
/// or function (parseInt).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobal {
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// type of the global itself
    pub type_: JsType,
    /// `new Name(...)` makes sense
    pub constructible: bool,
    /// type of `new Name()` / `Name()`
    pub instance_type: JsType,
    pub min_args: i32,
    pub max_args: i32,
    pub static_methods: VectorBuiltinFunction,
    pub static_properties: VectorStringViewAllocator,
    /// The parameters of `new Name(...)` (or of `Name(...)` for a function), if
    /// the model knows them. Empty if it knows only the arity.
    pub params: span<ArgSpec, *const ArgSpec>,
}

impl BuiltinGlobal {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            name: (*p1).name,
            type_: (*p1).type_,
            constructible: (*p1).constructible,
            instance_type: (*p1).instance_type,
            min_args: (*p1).min_args,
            max_args: (*p1).max_args,
            static_methods: VectorBuiltinFunction::new_move(&raw mut (*p1).static_methods),
            static_properties: VectorStringViewAllocator::new_move(&raw mut (*p1).static_properties),
            params: (*p1).params,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).constructible = (*p1).constructible;
        (*this).instance_type = (*p1).instance_type;
        (*this).min_args = (*p1).min_args;
        (*this).max_args = (*p1).max_args;
        VectorBuiltinFunction::construct_copy(&raw mut (*this).static_methods, &raw const (*p1).static_methods);
        VectorStringViewAllocator::construct_copy(
            &raw mut (*this).static_properties,
            &raw const (*p1).static_properties,
        );
        (*this).params = (*p1).params;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        (*this).constructible = (*p1).constructible;
        (*this).instance_type = (*p1).instance_type;
        (*this).min_args = (*p1).min_args;
        (*this).max_args = (*p1).max_args;
        VectorBuiltinFunction::assign_x(&raw mut (*this).static_methods, &raw const (*p1).static_methods);
        VectorStringViewAllocator::assign_x(&raw mut (*this).static_properties, &raw const (*p1).static_properties);
        (*this).params = (*p1).params;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorStringViewAllocator::destroy(&raw mut (*this).static_properties);
        VectorBuiltinFunction::destroy(&raw mut (*this).static_methods);
    }
}

impl New<*mut BuiltinGlobal, false, (), (), (), false> for BuiltinGlobal {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { BuiltinGlobal::new_move(p1) }
}

impl ConstructCopy<*const BuiltinGlobal, 0, (), (), (), (), (), (), (), (), (), (), 0> for BuiltinGlobal {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BuiltinGlobal::construct_copy(this, p1) }
}

impl AssignMove<*const BuiltinGlobal, (), ()> for BuiltinGlobal {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *const Self) -> *mut Self { BuiltinGlobal::assign(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for BuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BuiltinGlobal::destroy(this) }
}

impl rt::Destroy for BuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinGlobal) { BuiltinGlobal::destroy(this) }
}

/// A named list of the strings that a builtin accepts for one parameter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumList {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub values: VectorStringViewAllocator,
}

impl EnumList {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { name: (*p1).name, values: VectorStringViewAllocator::new_move(&raw mut (*p1).values) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStringViewAllocator::destroy(&raw mut (*this).values); }
}

impl New<*mut EnumList, false, (), (), (), false> for EnumList {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { EnumList::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for EnumList {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EnumList::destroy(this) }
}

impl rt::Destroy for EnumList {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumList) { EnumList::destroy(this) }
}

/// One key of an options bag, with the kind of its value. A generated bag
/// always has the required keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionKey {
    pub key: basic_string_view<i8, CharTraitsI8>,
    pub value: ArgSpec,
    pub required: bool,
}

/// A named options bag: the keys that a builtin reads from an object
/// argument. A generated bag has at least `min_keys` of these keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionsBag {
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub keys: VectorOptionKey,
    pub min_keys: i32,
}

impl OptionsBag {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { name: (*p1).name, keys: VectorOptionKey::new_move(&raw mut (*p1).keys), min_keys: (*p1).min_keys }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorOptionKey::destroy(&raw mut (*this).keys); }
}

impl New<*mut OptionsBag, false, (), (), (), false> for OptionsBag {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { OptionsBag::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for OptionsBag {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OptionsBag::destroy(this) }
}

impl rt::Destroy for OptionsBag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionsBag) { OptionsBag::destroy(this) }
}

/// V8 runtime functions usable with --allow-natives-syntax --fuzzing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunction {
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// number of arguments
    pub args: i32,
    /// type of the (first) argument, kFunction for most
    pub arg_type: JsType,
}

/// A callable member discovered on the target: a static method, a prototype
/// method or a getter (arity -1).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredMember {
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// Function.length; -1 for getters/plain properties
    pub arity: i32,
    /// True for a static that the target also reported as a constructor of its
    /// own (Intl.Locale, Temporal.PlainDate): a call needs `new`.
    pub constructor: bool,
}

/// A global (or dotted path such as "Intl.NumberFormat" or "d8.test") the
/// target exposes, as reported by Environment::introspection_script().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredApi {
    pub path: basic_string_view<i8, CharTraitsI8>,
    pub kind: DiscoveredApiKind,
    /// for functions/constructors
    pub arity: i32,
    /// own function-valued properties
    pub statics: VectorDiscoveredMember,
    /// prototype methods (constructors)
    pub methods: VectorDiscoveredMember,
    /// prototype accessors
    pub getters: VectorDiscoveredMember,
}

impl DiscoveredApi {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            path: basic_string_view::<i8, CharTraitsI8>::new(),
            kind: DiscoveredApiKind::Namespace,
            arity: 0,
            statics: VectorDiscoveredMember::new(),
            methods: VectorDiscoveredMember::new(),
            getters: VectorDiscoveredMember::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            path: (*p1).path,
            kind: (*p1).kind,
            arity: (*p1).arity,
            statics: VectorDiscoveredMember::new_move(&raw mut (*p1).statics),
            methods: VectorDiscoveredMember::new_move(&raw mut (*p1).methods),
            getters: VectorDiscoveredMember::new_move(&raw mut (*p1).getters),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorDiscoveredMember::destroy(&raw mut (*this).getters);
        VectorDiscoveredMember::destroy(&raw mut (*this).methods);
        VectorDiscoveredMember::destroy(&raw mut (*this).statics);
    }
}

impl New<*mut DiscoveredApi, false, (), (), (), false> for DiscoveredApi {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { DiscoveredApi::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for DiscoveredApi {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { DiscoveredApi::destroy(this) }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiscoveredApiKind {
    Function,
    Constructor,
    Namespace,
}

impl rt::Destroy for DiscoveredApi {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiscoveredApi) { DiscoveredApi::destroy(this) }
}

/// The static model of what d8 offers: a hand-written, typed core (what the
/// generators use for type-directed code) plus everything the target itself
/// reports about its globals when the session starts (what the DiscoveredApi
/// generator and the Explore mutator use to reach builtins nobody modelled).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment {
    pub globals: VectorBuiltinGlobalAllocator,
    pub types: VectorBuiltinType,
    pub natives: VectorNativeFunction,
    pub property_names: VectorStringViewAllocator,
    pub numbers: VectorF64Allocator,
    pub strings: VectorStringViewAllocator,
    pub regexps: VectorStringViewPairAllocatorStringView,
    pub discovered: VectorDiscoveredApi,
    /// Backing storage for the string_views of discovered entries.
    pub owned_strings: deque<basic_string<i8>>,
    /// Backing storage for the parameter lists (spans) of the typed model.
    pub owned_params: deque<VectorArgSpec>,
    pub enums: VectorEnumList,
    pub options: VectorOptionsBag,
    pub discovered_signatures: VectorDiscoveredSignatureEntry,
}

impl Environment {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorDiscoveredSignatureEntry::destroy(&raw mut (*this).discovered_signatures);
        VectorOptionsBag::destroy_2(&raw mut (*this).options);
        VectorEnumList::destroy_2(&raw mut (*this).enums);
        deque::<VectorArgSpec>::destroy_2::<21, 21>(&raw mut (*this).owned_params);
        deque::<basic_string<i8>>::destroy_2::<21, 21>(&raw mut (*this).owned_strings);
        VectorDiscoveredApi::destroy_2(&raw mut (*this).discovered);
        VectorStringViewPairAllocatorStringView::destroy(&raw mut (*this).regexps);
        VectorStringViewAllocator::destroy(&raw mut (*this).strings);
        VectorF64Allocator::destroy(&raw mut (*this).numbers);
        VectorStringViewAllocator::destroy(&raw mut (*this).property_names);
        VectorNativeFunction::destroy(&raw mut (*this).natives);
        VectorBuiltinType::destroy_2(&raw mut (*this).types);
        VectorBuiltinGlobalAllocator::destroy_2(&raw mut (*this).globals);
    }
}

impl Destroy<(), (), (), 0, 0, 0> for Environment {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Environment::destroy(this) }
}

/// A signature for a discovered path that the static model does not
/// cover (d8.test, the base64 methods of Uint8Array, ...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredSignatureEntry {
    pub path: basic_string_view<i8, CharTraitsI8>,
    pub member: basic_string_view<i8, CharTraitsI8>,
    pub prototype: bool,
    pub function: BuiltinFunction,
}

impl Environment {
    #[inline]
    pub unsafe fn globals(this: *const Self) -> *const VectorBuiltinGlobalAllocator { &raw const (*this).globals }

    #[inline]
    pub unsafe fn natives(this: *const Self) -> *const VectorNativeFunction { &raw const (*this).natives }

    #[inline]
    pub unsafe fn discovered(this: *const Self) -> *const VectorDiscoveredApi { &raw const (*this).discovered }

    /// Common property names for synthesized objects/accesses.
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> *const VectorStringViewAllocator {
        &raw const (*this).property_names
    }

    /// Interesting numbers, strings and regexps.
    #[inline]
    pub unsafe fn numbers(this: *const Self) -> *const VectorF64Allocator { &raw const (*this).numbers }

    #[inline]
    pub unsafe fn strings(this: *const Self) -> *const VectorStringViewAllocator { &raw const (*this).strings }

    #[inline]
    pub unsafe fn regexps(this: *const Self) -> *const VectorStringViewPairAllocatorStringView {
        &raw const (*this).regexps
    }
}

pub unsafe fn f(
    name: basic_string_view<i8, CharTraitsI8>,
    min_args: i32,
    max_args: i32,
    result: JsType,
    a0: JsType,
    a1: JsType,
    a2: JsType,
) -> BuiltinFunction {
    let mut f = BuiltinFunction {
        name,
        min_args,
        max_args,
        result,
        args: [JsType::Unknown, JsType::Unknown, JsType::Unknown],
        params: span::<ArgSpec, *const ArgSpec>::new(),
    };
    f.args[0] = a0;
    f.args[1] = a1;
    f.args[2] = a2;
    f
}

impl Environment {
    pub unsafe fn default() -> *const Self {
        if DEFAULT_INSTANCE_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()) as *mut Self;
            Self::construct(p);
            *DEFAULT_INSTANCE.p() = p;
            DEFAULT_INSTANCE_GUARD.end();
        }
        *DEFAULT_INSTANCE.p()
    }
}

pub static DEFAULT_INSTANCE: rt::Global<*const Environment> = rt::Global::zeroed();

pub static DEFAULT_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Environment {
    /// NOLINT(readability/fn_size)
    pub unsafe fn construct(this: *mut Self) {
        (*this).globals = VectorBuiltinGlobalAllocator::new();
        (*this).types = VectorBuiltinType::new();
        (*this).natives = VectorNativeFunction::new();
        (*this).property_names = VectorStringViewAllocator::new();
        (*this).numbers = VectorF64Allocator::new();
        (*this).strings = VectorStringViewAllocator::new();
        (*this).regexps = VectorStringViewPairAllocatorStringView::new();
        (*this).discovered = VectorDiscoveredApi::new();
        (*this).owned_strings = deque::<basic_string<i8>>::new();
        (*this).owned_params = deque::<VectorArgSpec>::new();
        (*this).enums = VectorEnumList::new();
        (*this).options = VectorOptionsBag::new();
        (*this).discovered_signatures = VectorDiscoveredSignatureEntry::new();
        // --- values by type -------------------------------------------------------
        // No resize() and grow(): they throw for the buffers that are not
        // resizable. The ResizableBuffer generator calls them on buffers
        // that are.
        {
            rt::temp!(t, [BuiltinType; 16]);
            let a = t.p() as *mut BuiltinType;
            (*a).type_ = JsType::Array;
            let t_2: [BuiltinFunction; 35] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"push".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"pop".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"shift".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"unshift".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"slice".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::Array,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"splice".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    3,
                    JsType::Array,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"concat".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"join".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reverse".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sort".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::Array,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"indexOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"includes".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"map".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Array,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"filter".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Array,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"forEach".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reduce".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"some".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Boolean,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"every".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Boolean,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"find".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"findIndex".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Number,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"findLast".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"findLastIndex".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Number,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fill".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    3,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"flat".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::Array,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"flatMap".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Array,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"at".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Unknown,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"keys".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"values".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"copyWithin".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    3,
                    JsType::Array,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"lastIndexOf".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toSorted".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::Array,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toReversed".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"with".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Array,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*a).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_2 as *const BuiltinFunction, __size: 35 },
            );
            let t_3: [basic_string_view<i8, CharTraitsI8>; 4] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"1".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*a).properties,
                InitializerListStringView {
                    __begin: &raw const t_3 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 4,
                },
            );
            (*a).writable = VectorStringViewAllocator::new();
            let v = a.add(1);
            (*v).type_ = JsType::String;
            let t_4: [BuiltinFunction; 29] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"charAt".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"charCodeAt".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"codePointAt".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"concat".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"indexOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"includes".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"startsWith".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"endsWith".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"slice".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"substring".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"substr".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"split".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::Array,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"replace".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"replaceAll".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::String,
                    JsType::String,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"repeat".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"padStart".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"padEnd".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"trim".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toUpperCase".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toLowerCase".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"at".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"match".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Unknown,
                    JsType::RegExp,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"matchAll".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::RegExp,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"search".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::RegExp,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"localeCompare".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"normalize".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isWellFormed".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_4 as *const BuiltinFunction, __size: 29 },
            );
            let t_5: [basic_string_view<i8, CharTraitsI8>; 3] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v).properties,
                InitializerListStringView {
                    __begin: &raw const t_5 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 3,
                },
            );
            (*v).writable = VectorStringViewAllocator::new();
            let v_2 = a.add(2);
            (*v_2).type_ = JsType::Number;
            let t_6: [BuiltinFunction; 5] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toFixed".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toPrecision".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toExponential".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_2).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_6 as *const BuiltinFunction, __size: 5 },
            );
            (*v_2).properties = VectorStringViewAllocator::new();
            (*v_2).writable = VectorStringViewAllocator::new();
            let v_3 = a.add(3);
            (*v_3).type_ = JsType::BigInt;
            let t_7: [BuiltinFunction; 2] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::BigInt,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_3).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_7 as *const BuiltinFunction, __size: 2 },
            );
            (*v_3).properties = VectorStringViewAllocator::new();
            (*v_3).writable = VectorStringViewAllocator::new();
            let v_4 = a.add(4);
            (*v_4).type_ = JsType::Object;
            let t_8: [BuiltinFunction; 5] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"hasOwnProperty".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isPrototypeOf".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"propertyIsEnumerable".as_ptr(),
                        __size: 20,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_4).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_8 as *const BuiltinFunction, __size: 5 },
            );
            let t_9: [basic_string_view<i8, CharTraitsI8>; 13] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"b".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"c".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"x".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"y".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"constructor".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"__proto__".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"valueOf".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toString".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"1".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_4).properties,
                InitializerListStringView {
                    __begin: &raw const t_9 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 13,
                },
            );
            (*v_4).writable = VectorStringViewAllocator::new();
            let v_5 = a.add(5);
            (*v_5).type_ = JsType::Function;
            let t_10: [BuiltinFunction; 4] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"call".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"apply".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Array,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bind".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_5).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_10 as *const BuiltinFunction, __size: 4 },
            );
            let t_11: [basic_string_view<i8, CharTraitsI8>; 3] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prototype".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_5).properties,
                InitializerListStringView {
                    __begin: &raw const t_11 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 3,
                },
            );
            (*v_5).writable = VectorStringViewAllocator::new();
            let v_6 = a.add(6);
            (*v_6).type_ = JsType::Class;
            let t_12: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toString".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_6).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_12 as *const BuiltinFunction, __size: 1 },
            );
            let t_13: [basic_string_view<i8, CharTraitsI8>; 3] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"prototype".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_6).properties,
                InitializerListStringView {
                    __begin: &raw const t_13 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 3,
                },
            );
            (*v_6).writable = VectorStringViewAllocator::new();
            let v_7 = a.add(7);
            (*v_7).type_ = JsType::RegExp;
            let t_14: [BuiltinFunction; 3] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"test".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"exec".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Unknown,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_7).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_14 as *const BuiltinFunction, __size: 3 },
            );
            let t_15: [basic_string_view<i8, CharTraitsI8>; 5] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"lastIndex".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"source".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"flags".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"global".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sticky".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_7).properties,
                InitializerListStringView {
                    __begin: &raw const t_15 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 5,
                },
            );
            (*v_7).writable = VectorStringViewAllocator::new();
            let v_8 = a.add(8);
            (*v_8).type_ = JsType::Map;
            let t_16: [BuiltinFunction; 9] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Map,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"has".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"delete".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"clear".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Nullish,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"keys".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"values".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"forEach".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_8).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_16 as *const BuiltinFunction, __size: 9 },
            );
            let t_17: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"size".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_8).properties,
                InitializerListStringView {
                    __begin: &raw const t_17 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_8).writable = VectorStringViewAllocator::new();
            let v_9 = a.add(9);
            (*v_9).type_ = JsType::Set;
            let t_18: [BuiltinFunction; 8] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"add".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Set,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"has".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"delete".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"clear".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Nullish,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"values".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"forEach".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"union".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Set,
                    JsType::Set,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"intersection".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Set,
                    JsType::Set,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_9).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_18 as *const BuiltinFunction, __size: 8 },
            );
            let t_19: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"size".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_9).properties,
                InitializerListStringView {
                    __begin: &raw const t_19 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_9).writable = VectorStringViewAllocator::new();
            let v_10 = a.add(10);
            (*v_10).type_ = JsType::Promise;
            let t_20: [BuiltinFunction; 3] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"then".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Promise,
                    JsType::Function,
                    JsType::Function,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"catch".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"finally".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_10).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_20 as *const BuiltinFunction, __size: 3 },
            );
            (*v_10).properties = VectorStringViewAllocator::new();
            (*v_10).writable = VectorStringViewAllocator::new();
            let v_11 = a.add(11);
            (*v_11).type_ = JsType::TypedArray;
            let t_21: [BuiltinFunction; 11] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fill".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    3,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Array,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"subarray".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"slice".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"map".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::TypedArray,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sort".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::TypedArray,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"indexOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"join".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reverse".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::TypedArray,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"at".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"copyWithin".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    3,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_11).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_21 as *const BuiltinFunction, __size: 11 },
            );
            let t_22: [basic_string_view<i8, CharTraitsI8>; 6] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"length".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"byteLength".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"byteOffset".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"buffer".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"0".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"1".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_11).properties,
                InitializerListStringView {
                    __begin: &raw const t_22 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 6,
                },
            );
            (*v_11).writable = VectorStringViewAllocator::new();
            let v_12 = a.add(12);
            (*v_12).type_ = JsType::ArrayBuffer;
            let t_23: [BuiltinFunction; 2] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"slice".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::ArrayBuffer,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"transfer".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::ArrayBuffer,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_12).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_23 as *const BuiltinFunction, __size: 2 },
            );
            let t_24: [basic_string_view<i8, CharTraitsI8>; 5] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"byteLength".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"maxByteLength".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"resizable".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"detached".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"growable".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_12).properties,
                InitializerListStringView {
                    __begin: &raw const t_24 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 5,
                },
            );
            (*v_12).writable = VectorStringViewAllocator::new();
            let v_13 = a.add(13);
            (*v_13).type_ = JsType::Date;
            let t_25: [BuiltinFunction; 5] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getTime".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getFullYear".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toISOString".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"setTime".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_13).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_25 as *const BuiltinFunction, __size: 5 },
            );
            (*v_13).properties = VectorStringViewAllocator::new();
            (*v_13).writable = VectorStringViewAllocator::new();
            let v_14 = a.add(14);
            (*v_14).type_ = JsType::Error;
            let t_26: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toString".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_14).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_26 as *const BuiltinFunction, __size: 1 },
            );
            let t_27: [basic_string_view<i8, CharTraitsI8>; 3] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"message".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"stack".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_14).properties,
                InitializerListStringView {
                    __begin: &raw const t_27 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 3,
                },
            );
            (*v_14).writable = VectorStringViewAllocator::new();
            let v_15 = a.add(15);
            (*v_15).type_ = JsType::Symbol;
            let t_28: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toString".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_15).methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_28 as *const BuiltinFunction, __size: 1 },
            );
            let t_29: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"description".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_15).properties,
                InitializerListStringView {
                    __begin: &raw const t_29 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_15).writable = VectorStringViewAllocator::new();
            VectorBuiltinType::assign_initializer_list_initializer_list_2(
                &raw mut (*this).types,
                initializer_list::<BuiltinType> { __begin: t.live() as *const BuiltinType, __size: 16 },
            );
        }
        // A store to a getter of a prototype does nothing (or throws in strict
        // code). These properties are data properties that a store changes.
        for type_ in rt::each(
            VectorBuiltinType::begin(&raw mut (*this).types).__i,
            VectorBuiltinType::end(&raw mut (*this).types).__i,
        ) {
            match (*type_).type_ {
                JsType::Array => {
                    VectorStringViewAllocator::assign_initializer_list(
                        &raw mut (*type_).writable,
                        InitializerListStringView {
                            __begin: &[
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"length".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"0".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"1".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ] as *const [basic_string_view<i8, CharTraitsI8>; 3]
                                as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                }
                JsType::RegExp => {
                    VectorStringViewAllocator::assign_initializer_list(
                        &raw mut (*type_).writable,
                        InitializerListStringView {
                            __begin: &[basic_string_view::<i8, CharTraitsI8> {
                                __data: c"lastIndex".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            }] as *const [basic_string_view<i8, CharTraitsI8>; 1]
                                as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                }
                JsType::TypedArray => {
                    VectorStringViewAllocator::assign_initializer_list(
                        &raw mut (*type_).writable,
                        InitializerListStringView {
                            __begin: &[
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"0".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"1".as_ptr(),
                                    __size: 1,
                                    _of: std::marker::PhantomData,
                                },
                            ] as *const [basic_string_view<i8, CharTraitsI8>; 2]
                                as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                }
                JsType::Function => {
                    VectorStringViewAllocator::assign_initializer_list(
                        &raw mut (*type_).writable,
                        InitializerListStringView {
                            __begin: &[basic_string_view::<i8, CharTraitsI8> {
                                __data: c"prototype".as_ptr(),
                                __size: 9,
                                _of: std::marker::PhantomData,
                            }] as *const [basic_string_view<i8, CharTraitsI8>; 1]
                                as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 1,
                        },
                    );
                }
                JsType::Error => {
                    VectorStringViewAllocator::assign_initializer_list(
                        &raw mut (*type_).writable,
                        InitializerListStringView {
                            __begin: &[
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"message".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"name".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                            ] as *const [basic_string_view<i8, CharTraitsI8>; 2]
                                as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                }
                _ => {}
            }
        }
        // --- globals --------------------------------------------------------------
        {
            rt::temp!(t, [BuiltinGlobal; 50]);
            let a = t.p() as *mut BuiltinGlobal;
            (*a).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Object".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            };
            (*a).type_ = JsType::Class;
            (*a).constructible = true;
            (*a).instance_type = JsType::Object;
            (*a).min_args = 0;
            (*a).max_args = 1;
            let t_2: [BuiltinFunction; 18] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"keys".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Array,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"values".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Array,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"entries".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Array,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"assign".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    3,
                    JsType::Object,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"freeze".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"seal".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"preventExtensions".as_ptr(),
                        __size: 17,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isFrozen".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"create".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getPrototypeOf".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"setPrototypeOf".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Object,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"defineProperty".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Object,
                    JsType::Object,
                    JsType::String,
                    JsType::Object,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getOwnPropertyNames".as_ptr(),
                        __size: 19,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Array,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getOwnPropertyDescriptor".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Object,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fromEntries".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"groupBy".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Object,
                    JsType::Array,
                    JsType::Function,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"is".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"hasOwn".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*a).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_2 as *const BuiltinFunction, __size: 18 },
            );
            let t_3: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*a).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_3 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*a).params = span::<ArgSpec, *const ArgSpec>::new();
            let v = a.add(1);
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Array".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            };
            (*v).type_ = JsType::Class;
            (*v).constructible = true;
            (*v).instance_type = JsType::Array;
            (*v).min_args = 0;
            (*v).max_args = 3;
            let t_4: [BuiltinFunction; 3] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"of".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isArray".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_4 as *const BuiltinFunction, __size: 3 },
            );
            let t_5: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_5 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_2 = a.add(2);
            (*v_2).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Function".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            };
            (*v_2).type_ = JsType::Class;
            (*v_2).constructible = true;
            (*v_2).instance_type = JsType::Function;
            (*v_2).min_args = 0;
            (*v_2).max_args = 2;
            (*v_2).static_methods = VectorBuiltinFunction::new();
            let t_6: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_2).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_6 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_2).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_3 = a.add(3);
            (*v_3).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"String".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            };
            (*v_3).type_ = JsType::Class;
            (*v_3).constructible = false;
            (*v_3).instance_type = JsType::String;
            (*v_3).min_args = 0;
            (*v_3).max_args = 1;
            let t_7: [BuiltinFunction; 3] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fromCharCode".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::String,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fromCodePoint".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    2,
                    JsType::String,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"raw".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::String,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_3).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_7 as *const BuiltinFunction, __size: 3 },
            );
            let t_8: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_3).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_8 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_3).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_4 = a.add(4);
            (*v_4).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Number".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            };
            (*v_4).type_ = JsType::Class;
            (*v_4).constructible = false;
            (*v_4).instance_type = JsType::Number;
            (*v_4).min_args = 0;
            (*v_4).max_args = 1;
            let t_9: [BuiltinFunction; 6] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isInteger".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isSafeInteger".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isNaN".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"isFinite".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parseFloat".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parseInt".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Number,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_4).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_9 as *const BuiltinFunction, __size: 6 },
            );
            let t_10: [basic_string_view<i8, CharTraitsI8>; 8] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MAX_SAFE_INTEGER".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MIN_SAFE_INTEGER".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MAX_VALUE".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"MIN_VALUE".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"EPSILON".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"NaN".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"POSITIVE_INFINITY".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"NEGATIVE_INFINITY".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_4).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_10 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 8,
                },
            );
            (*v_4).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(5) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Boolean".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_5 = a.add(6);
            (*v_5).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Symbol".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            };
            (*v_5).type_ = JsType::Function;
            (*v_5).constructible = false;
            (*v_5).instance_type = JsType::Symbol;
            (*v_5).min_args = 0;
            (*v_5).max_args = 1;
            let t_11: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"for".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                1,
                1,
                JsType::Symbol,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_5).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_11 as *const BuiltinFunction, __size: 1 },
            );
            let t_12: [basic_string_view<i8, CharTraitsI8>; 12] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"iterator".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"asyncIterator".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"hasInstance".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toPrimitive".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toStringTag".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"species".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"isConcatSpreadable".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"match".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"replace".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"split".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"unscopables".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"dispose".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_5).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_12 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 12,
                },
            );
            (*v_5).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_6 = a.add(7);
            (*v_6).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"BigInt".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            };
            (*v_6).type_ = JsType::Function;
            (*v_6).constructible = false;
            (*v_6).instance_type = JsType::BigInt;
            (*v_6).min_args = 1;
            (*v_6).max_args = 1;
            let t_13: [BuiltinFunction; 2] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"asIntN".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::BigInt,
                    JsType::Number,
                    JsType::BigInt,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"asUintN".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::BigInt,
                    JsType::Number,
                    JsType::BigInt,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_6).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_13 as *const BuiltinFunction, __size: 2 },
            );
            (*v_6).static_properties = VectorStringViewAllocator::new();
            (*v_6).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_7 = a.add(8);
            (*v_7).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Math".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            };
            (*v_7).type_ = JsType::Object;
            (*v_7).constructible = false;
            (*v_7).instance_type = JsType::Object;
            (*v_7).min_args = 0;
            (*v_7).max_args = 0;
            let t_14: [BuiltinFunction; 22] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"abs".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"floor".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ceil".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"round".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"trunc".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sign".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sqrt".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"cbrt".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"pow".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"max".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"min".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"random".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"sin".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"cos".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"atan2".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"log".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"exp".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"imul".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"clz32".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fround".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"hypot".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"f16round".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_7).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_14 as *const BuiltinFunction, __size: 22 },
            );
            let t_15: [basic_string_view<i8, CharTraitsI8>; 4] = [
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PI".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"E".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LN2".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SQRT2".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_7).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_15 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 4,
                },
            );
            (*v_7).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_8 = a.add(9);
            (*v_8).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"JSON".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            };
            (*v_8).type_ = JsType::Object;
            (*v_8).constructible = false;
            (*v_8).instance_type = JsType::Object;
            (*v_8).min_args = 0;
            (*v_8).max_args = 0;
            let t_16: [BuiltinFunction; 3] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"stringify".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    3,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"parse".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Unknown,
                    JsType::String,
                    JsType::Function,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"rawJSON".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_8).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_16 as *const BuiltinFunction, __size: 3 },
            );
            (*v_8).static_properties = VectorStringViewAllocator::new();
            (*v_8).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_9 = a.add(10);
            (*v_9).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Reflect".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            };
            (*v_9).type_ = JsType::Object;
            (*v_9).constructible = false;
            (*v_9).instance_type = JsType::Object;
            (*v_9).min_args = 0;
            (*v_9).max_args = 0;
            let t_17: [BuiltinFunction; 10] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    3,
                    JsType::Unknown,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"has".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ownKeys".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Array,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"apply".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Array,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"construct".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    3,
                    JsType::Object,
                    JsType::Class,
                    JsType::Array,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"defineProperty".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::String,
                    JsType::Object,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"deleteProperty".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getPrototypeOf".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"setPrototypeOf".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Boolean,
                    JsType::Object,
                    JsType::Object,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_9).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_17 as *const BuiltinFunction, __size: 10 },
            );
            (*v_9).static_properties = VectorStringViewAllocator::new();
            (*v_9).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_10 = a.add(11);
            (*v_10).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Map".as_ptr(),
                __size: 3,
                _of: std::marker::PhantomData,
            };
            (*v_10).type_ = JsType::Class;
            (*v_10).constructible = true;
            (*v_10).instance_type = JsType::Map;
            (*v_10).min_args = 0;
            (*v_10).max_args = 1;
            let t_18: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"groupBy".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                2,
                2,
                JsType::Map,
                JsType::Array,
                JsType::Function,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_10).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_18 as *const BuiltinFunction, __size: 1 },
            );
            (*v_10).static_properties = VectorStringViewAllocator::new();
            (*v_10).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(12) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Set".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Set,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(13) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakMap".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakMap,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(14) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakSet".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakSet,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(15) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakRef".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakRef,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(16) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"FinalizationRegistry".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::FinalizationRegistry,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_11 = a.add(17);
            (*v_11).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Promise".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            };
            (*v_11).type_ = JsType::Class;
            (*v_11).constructible = true;
            (*v_11).instance_type = JsType::Promise;
            (*v_11).min_args = 1;
            (*v_11).max_args = 1;
            let t_19: [BuiltinFunction; 8] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"resolve".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::Promise,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"reject".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    1,
                    JsType::Promise,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"all".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"allSettled".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"race".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"any".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::Promise,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"withResolvers".as_ptr(),
                        __size: 13,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    0,
                    JsType::Object,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"try".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    2,
                    JsType::Promise,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_11).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_19 as *const BuiltinFunction, __size: 8 },
            );
            (*v_11).static_properties = VectorStringViewAllocator::new();
            (*v_11).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(18) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"RegExp".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::RegExp,
                min_args: 1,
                max_args: 2,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_12 = a.add(19);
            (*v_12).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Date".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            };
            (*v_12).type_ = JsType::Class;
            (*v_12).constructible = true;
            (*v_12).instance_type = JsType::Date;
            (*v_12).min_args = 0;
            (*v_12).max_args = 1;
            let t_20: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"now".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                0,
                0,
                JsType::Number,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_12).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_20 as *const BuiltinFunction, __size: 1 },
            );
            (*v_12).static_properties = VectorStringViewAllocator::new();
            (*v_12).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_13 = a.add(20);
            (*v_13).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Error".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            };
            (*v_13).type_ = JsType::Class;
            (*v_13).constructible = true;
            (*v_13).instance_type = JsType::Error;
            (*v_13).min_args = 0;
            (*v_13).max_args = 2;
            let t_21: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"captureStackTrace".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                1,
                1,
                JsType::Nullish,
                JsType::Object,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_13).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_21 as *const BuiltinFunction, __size: 1 },
            );
            (*v_13).static_properties = VectorStringViewAllocator::new();
            (*v_13).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(21) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TypeError".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Error,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(22) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"RangeError".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Error,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_14 = a.add(23);
            (*v_14).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"ArrayBuffer".as_ptr(),
                __size: 11,
                _of: std::marker::PhantomData,
            };
            (*v_14).type_ = JsType::Class;
            (*v_14).constructible = true;
            (*v_14).instance_type = JsType::ArrayBuffer;
            (*v_14).min_args = 1;
            (*v_14).max_args = 2;
            let t_22: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"isView".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                1,
                1,
                JsType::Boolean,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_14).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_22 as *const BuiltinFunction, __size: 1 },
            );
            (*v_14).static_properties = VectorStringViewAllocator::new();
            (*v_14).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(24) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SharedArrayBuffer".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::SharedArrayBuffer,
                min_args: 1,
                max_args: 2,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(25) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"DataView".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::DataView,
                min_args: 1,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_15 = a.add(26);
            (*v_15).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Uint8Array".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            };
            (*v_15).type_ = JsType::Class;
            (*v_15).constructible = true;
            (*v_15).instance_type = JsType::TypedArray;
            (*v_15).min_args = 0;
            (*v_15).max_args = 3;
            let t_23: [BuiltinFunction; 2] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    1,
                    1,
                    JsType::TypedArray,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"of".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    0,
                    3,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Number,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_15).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_23 as *const BuiltinFunction, __size: 2 },
            );
            let t_24: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"BYTES_PER_ELEMENT".as_ptr(),
                __size: 17,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_15).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_24 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_15).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(27) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Int8Array".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(28) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint8ClampedArray".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(29) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Int16Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(30) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint16Array".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(31) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Int32Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(32) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint32Array".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(33) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Float32Array".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(34) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Float64Array".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(35) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"BigInt64Array".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(36) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"BigUint64Array".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(37) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Float16Array".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            let v_16 = a.add(38);
            (*v_16).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Proxy".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            };
            (*v_16).type_ = JsType::Class;
            (*v_16).constructible = true;
            (*v_16).instance_type = JsType::Object;
            (*v_16).min_args = 2;
            (*v_16).max_args = 2;
            let t_25: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"revocable".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                2,
                2,
                JsType::Object,
                JsType::Object,
                JsType::Object,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_16).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_25 as *const BuiltinFunction, __size: 1 },
            );
            (*v_16).static_properties = VectorStringViewAllocator::new();
            (*v_16).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_17 = a.add(39);
            (*v_17).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Atomics".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            };
            (*v_17).type_ = JsType::Object;
            (*v_17).constructible = false;
            (*v_17).instance_type = JsType::Object;
            (*v_17).min_args = 0;
            (*v_17).max_args = 0;
            let t_26: [BuiltinFunction; 4] = [
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"add".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Number,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"load".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    2,
                    2,
                    JsType::Number,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"store".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    3,
                    3,
                    JsType::Number,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                ),
                f(
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"compareExchange".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    4,
                    4,
                    JsType::Number,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_17).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_26 as *const BuiltinFunction, __size: 4 },
            );
            (*v_17).static_properties = VectorStringViewAllocator::new();
            (*v_17).params = span::<ArgSpec, *const ArgSpec>::new();
            let v_18 = a.add(40);
            (*v_18).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Iterator".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            };
            (*v_18).type_ = JsType::Class;
            (*v_18).constructible = false;
            (*v_18).instance_type = JsType::Object;
            (*v_18).min_args = 0;
            (*v_18).max_args = 0;
            let t_27: [BuiltinFunction; 1] = [f(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"from".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                1,
                1,
                JsType::Object,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v_18).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_27 as *const BuiltinFunction, __size: 1 },
            );
            let t_28: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v_18).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_28 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v_18).params = span::<ArgSpec, *const ArgSpec>::new();
            *a.add(41) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"globalThis".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(42) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parseInt".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Number,
                min_args: 1,
                max_args: 2,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(43) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"parseFloat".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Number,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(44) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"isNaN".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(45) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"isFinite".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(46) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"encodeURIComponent".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(47) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"decodeURIComponent".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(48) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"escape".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(49) = BuiltinGlobal {
                name: basic_string_view::<i8, CharTraitsI8> {
                    __data: c"gc".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Nullish,
                min_args: 0,
                max_args: 1,
                static_methods: VectorBuiltinFunction::new(),
                static_properties: VectorStringViewAllocator::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            VectorBuiltinGlobalAllocator::assign_initializer_list_initializer_list_2(
                &raw mut (*this).globals,
                initializer_list::<BuiltinGlobal> { __begin: t.live() as *const BuiltinGlobal, __size: 50 },
            );
        }
        // --- natives (all safe with --fuzzing)
        // --------------------------------------
        // Special values and GC natives of Fuzzilli's V8 profile. The
        // NativeCall generator gives several of them a fixed argument shape
        // (generators/values_generators.cc).
        VectorNativeFunction::assign_initializer_list_native_function(
            &raw mut (*this).natives,
            initializer_list::<NativeFunction> {
                __begin: &[
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"PrepareFunctionForOptimization".as_ptr(),
                            __size: 30,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeFunctionOnNextCall".as_ptr(),
                            __size: 26,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeMaglevOnNextCall".as_ptr(),
                            __size: 24,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"CompileBaseline".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"DeoptimizeFunction".as_ptr(),
                            __size: 18,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"DeoptimizeNow".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"NeverOptimizeFunction".as_ptr(),
                            __size: 21,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Function,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"OptimizeOsr".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"BaselineOsr".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"SimulateNewspaceFull".as_ptr(),
                            __size: 20,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ArrayBufferDetach".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::ArrayBuffer,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HaveSameMap".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        args: 2,
                        arg_type: JsType::Object,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HasFastProperties".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Object,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HasSmiElements".as_ptr(),
                            __size: 14,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Array,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HasDoubleElements".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Array,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HasHoleyElements".as_ptr(),
                            __size: 16,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Array,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"HasDictionaryElements".as_ptr(),
                            __size: 21,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Array,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"NormalizeElements".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Array,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ToFastProperties".as_ptr(),
                            __size: 16,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Object,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"InternalizeString".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ConstructConsString".as_ptr(),
                            __size: 19,
                            _of: std::marker::PhantomData,
                        },
                        args: 2,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ConstructSlicedString".as_ptr(),
                            __size: 21,
                            _of: std::marker::PhantomData,
                        },
                        args: 2,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"FlattenString".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"IsBeingInterpreted".as_ptr(),
                            __size: 18,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"SetAllocationTimeout".as_ptr(),
                            __size: 20,
                            _of: std::marker::PhantomData,
                        },
                        args: 2,
                        arg_type: JsType::Number,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"WasmStruct".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"WasmArray".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"GetHoleNaN".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"GetUndefinedNaN".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"AllocateHeapNumberWithValue".as_ptr(),
                            __size: 27,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Number,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ConstructThinString".as_ptr(),
                            __size: 19,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"ConstructInternalizedString".as_ptr(),
                            __size: 27,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::String,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"MajorGCForCompilerTesting".as_ptr(),
                            __size: 25,
                            _of: std::marker::PhantomData,
                        },
                        args: 0,
                        arg_type: JsType::Unknown,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"SetDispatchTableGCInterval".as_ptr(),
                            __size: 26,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Number,
                    },
                    NativeFunction {
                        name: basic_string_view::<i8, CharTraitsI8> {
                            __data: c"VerifyType".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        args: 1,
                        arg_type: JsType::Unknown,
                    },
                ] as *const [NativeFunction; 35] as *const NativeFunction,
                __size: 35,
            },
        );
        VectorStringViewAllocator::assign_initializer_list(
            &raw mut (*this).property_names,
            InitializerListStringView {
                __begin: &[
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"b".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"c".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"d".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"x".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"y".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"z".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"foo".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bar".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"baz".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"length".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"name".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"value".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"constructor".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"prototype".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"__proto__".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"set".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"then".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"next".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"done".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"0".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"1".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"2".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"100".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"4294967295".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"-1".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"1.5".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"key".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"size".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"callee".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"caller".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"arguments".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol.iterator".as_ptr(),
                        __size: 15,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol.toPrimitive".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol.hasInstance".as_ptr(),
                        __size: 18,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Symbol.species".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    },
                ] as *const [basic_string_view<i8, CharTraitsI8>; 39]
                    as *const basic_string_view<i8, CharTraitsI8>,
                __size: 39,
            },
        );
        VectorF64Allocator::assign_initializer_list(
            &raw mut (*this).numbers,
            initializer_list::<f64> {
                __begin: &[
                    0.0f64,
                    -0.0,
                    1.0,
                    -1.0,
                    2.0,
                    3.0,
                    4.0,
                    7.0,
                    8.0,
                    1e01,
                    16.0,
                    31.0,
                    32.0,
                    42.0,
                    63.0,
                    64.0,
                    1e02,
                    127.0,
                    128.0,
                    255.0,
                    256.0,
                    1e03,
                    1023.0,
                    1024.0,
                    4095.0,
                    4096.0,
                    65535.0,
                    65536.0,
                    1e5,
                    1e6,
                    16777215.0,
                    16777216.0,
                    /* the largest Smi with 31-bit Smis */ 1073741823.0,
                    /* one more: a heap number with 31-bit Smis */ 1073741824.0,
                    /* the smallest Smi with 31-bit Smis */ -1073741824.0,
                    /* one less */ -1073741825.0,
                    2147483647.0,
                    2147483648.0,
                    -2147483648.0,
                    -2147483649.0,
                    4294967295.0,
                    4294967296.0,
                    1e10,
                    9007199254740991.0,
                    9007199254740992.0,
                    -9007199254740991.0,
                    1e21,
                    1e300,
                    f64::MAX,
                    5e-324,
                    f64::MIN_POSITIVE,
                    0.1,
                    0.5,
                    1.5,
                    -1.5,
                    0.3,
                    1.0 / 3.0,
                    f64::NAN,
                    f64::INFINITY,
                    -f64::INFINITY,
                ] as *const [f64; 60] as *const f64,
                __size: 60,
            },
        );
        VectorStringViewAllocator::assign_initializer_list(
            &raw mut (*this).strings,
            InitializerListStringView {
                __begin: &[
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: rt::EMPTY.as_ptr(),
                        __size: 0,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"a".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"ab".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"abc".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"foo".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"bar".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"0".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"1".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"-1".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"1.5".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"NaN".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"undefined".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"null".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"true".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"length".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"constructor".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"__proto__".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"valueOf".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"prototype".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"hello world".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"éèà".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"€".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"😀".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"\\u0000".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" ".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"\t\n".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"x".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"\x7f".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"\\n".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                ] as *const [basic_string_view<i8, CharTraitsI8>; 30]
                    as *const basic_string_view<i8, CharTraitsI8>,
                __size: 30,
            },
        );
        VectorStringViewPairAllocatorStringView::assign_initializer_list_string_view(
            &raw mut (*this).regexps,
            initializer_list::<PairStringViewBasicStringViewStringView> {
                __begin: &[
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<2, 1>(
                        rt::literal(b"a\0"),
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<7, 2>(
                        rt::literal(b"(a|b)*\0"),
                        rt::literal(b"g\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<4, 2>(
                        rt::literal(b"\\d+\0"),
                        rt::literal(b"u\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<3, 2>(
                        rt::literal(b"^$\0"),
                        rt::literal(b"m\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<7, 3>(
                        rt::literal(b"[a-z]+\0"),
                        rt::literal(b"gi\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<13, 1>(
                        rt::literal(b"(?<x>a)\\k<x>\0"),
                        rt::EMPTY.as_ptr() as *const [i8; 1],
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<2, 2>(
                        rt::literal(b".\0"),
                        rt::literal(b"s\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<4, 2>(
                        rt::literal(b"a*?\0"),
                        rt::literal(b"y\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<6, 2>(
                        rt::literal(b"\\p{L}\0"),
                        rt::literal(b"v\0"),
                    ),
                    PairStringViewBasicStringViewStringView::with_u1_i8_2::<5, 2>(
                        rt::literal(b"(?:)\0"),
                        rt::literal(b"d\0"),
                    ),
                ] as *const [PairStringViewBasicStringViewStringView; 10]
                    as *const PairStringViewBasicStringViewStringView,
                __size: 10,
            },
        );
        Self::add_typed_model(this);
    }

    pub unsafe fn for_type(this: *const Self, type_: JsType) -> *const BuiltinType {
        for t in rt::each(
            VectorBuiltinType::begin_const(&raw const (*this).types).__i,
            VectorBuiltinType::end_const(&raw const (*this).types).__i,
        ) {
            if (*t).type_ == type_ {
                return t;
            }
        }
        std::ptr::null::<BuiltinType>()
    }

    pub unsafe fn global(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *const BuiltinGlobal {
        for g in rt::each(
            VectorBuiltinGlobalAllocator::begin_const(&raw const (*this).globals).__i,
            VectorBuiltinGlobalAllocator::end_const(&raw const (*this).globals).__i,
        ) {
            if eq((*g).name, name) {
                return g;
            }
        }
        std::ptr::null::<BuiltinGlobal>()
    }

    /// Globals whose instance_type is `type` and that are constructible.
    pub unsafe fn constructors_of(ret: *mut VectorBuiltinGlobalPtrAllocator, this: *const Self, type_: JsType) {
        *ret = VectorBuiltinGlobalPtrAllocator::new();
        let _result = rt::guard(ret);
        for g in rt::each(
            VectorBuiltinGlobalAllocator::begin_const(&raw const (*this).globals).__i,
            VectorBuiltinGlobalAllocator::end_const(&raw const (*this).globals).__i,
        ) {
            if (*g).constructible && (*g).instance_type == type_ {
                VectorBuiltinGlobalPtrAllocator::push_back_move_move(ret, g);
            }
        }
        core::mem::forget(_result);
    }

    /// Number of discovered members (statics + methods + getters), for logs.
    pub unsafe fn discovered_member_count(this: *const Self) -> usize {
        let mut n: usize = 0;
        for api in rt::each(
            VectorDiscoveredApi::begin_const(&raw const (*this).discovered).__i,
            VectorDiscoveredApi::end_const(&raw const (*this).discovered).__i,
        ) {
            n = n.wrapping_add(
                VectorDiscoveredMember::size(&raw const (*api).statics)
                    .wrapping_add(VectorDiscoveredMember::size(&raw const (*api).methods))
                    .wrapping_add(VectorDiscoveredMember::size(&raw const (*api).getters)),
            );
        }
        n
    }

    pub unsafe fn intern(
        this: *mut Self,
        mut text: basic_string_view<i8, CharTraitsI8>,
    ) -> basic_string_view<i8, CharTraitsI8> {
        deque::<basic_string<i8>>::emplace_back_string_view(&raw mut (*this).owned_strings, &raw mut text);
        <basic_string<i8>>::to_string_view(deque::<basic_string<i8>>::back::<21>(&raw mut (*this).owned_strings))
    }

    /// JavaScript that enumerates the target's globals and prints them as one
    /// JSON line via redline('REDLINE_PRINT', ...).
    pub unsafe fn introspection_script() -> basic_string_view<i8, CharTraitsI8> {
        // Printed as one JSON line: [{"p": "Intl.NumberFormat", "k": "C", "a": 0,
        // "s": [["supportedLocalesOf", 1]], "m": [["format", 1], ...], "g":
        // ["<getter name>", ...]}, ...]. Kinds: F function, C constructor, N
        // namespace object. Shell I/O, process control, threads and WebAssembly
        // are left out on purpose. The deny list names globals and members
        // (`d8.terminateNow`). A call of d8.terminateNow() ends the script, and no
        // try/catch can stop it.
        basic_string_view::<i8, CharTraitsI8>::from_s(INTROSPECTION_SCRIPT_SCRIPT.p() as *const i8)
    }
}

/// Printed as one JSON line: [{"p": "Intl.NumberFormat", "k": "C", "a": 0,
/// "s": [["supportedLocalesOf", 1]], "m": [["format", 1], ...], "g":
/// ["<getter name>", ...]}, ...]. Kinds: F function, C constructor, N
/// namespace object. Shell I/O, process control, threads and WebAssembly
/// are left out on purpose. The deny list names globals and members
/// (`d8.terminateNow`). A call of d8.terminateNow() ends the script, and no
/// try/catch can stop it.
pub static INTROSPECTION_SCRIPT_SCRIPT: rt::Const<[i8; 4373]> = rt::Const::new(unsafe {
    rt::chars(b"(function() {\n  const out = [];\n  const seen = new Set();\n  const deny = new Set(['print', 'printErr', 'write', 'quit', 'load', 'read', 'readline',\n    'readbuffer', 'os', 'version', 'Worker', 'redline', 'testRunner',\n    'globalThis', 'setTimeout', 'queueMicrotask', 'arguments', '__redline_explore',\n    'd8.file', 'd8.log', 'd8.terminate', 'd8.terminateNow', 'd8.quit', 'd8.debugger',\n    'd8.profiler', 'd8.dom', 'd8.wasm', 'd8.promise.setHooks',\n    'Realm.dispose', 'Realm.navigate', 'Realm.detachGlobal', 'performance.measureMemory',\n    'Atomics.wait', 'Atomics.waitAsync', 'Atomics.pause']);\n  function isConstructor(f) {\n    try { Reflect.construct(function() {}, [], f); return true; } catch (e) { return false; }\n  }\n  function members(o, path) {\n    const statics = [], getters = [];\n    let names;\n    try { names = Object.getOwnPropertyNames(o); } catch (e) { return [statics, getters]; }\n    for (const n of names) {\n      if (deny.has(path + '.' + n) || n === 'constructor' || n === 'prototype' || n === '__proto__' ||\n          n === 'caller' || n === 'callee' || n === 'arguments' || n === 'length' ||\n          n === 'name') continue;\n      let d;\n      try { d = Object.getOwnPropertyDescriptor(o, n); } catch (e) { continue; }\n      if (!d) continue;\n      if (typeof d.get === 'function') { getters.push(n); continue; }\n      if (typeof d.value === 'function') {\n        let a = d.value.length;\n        statics.push([n, (typeof a === 'number' && a >= 0 && a < 10) ? a : 1]);\n      }\n    }\n    return [statics, getters];\n  }\n  function describe(path, v, depth) {\n    if (seen.has(v)) return;\n    const t = typeof v;\n    if (t === 'function') {\n      seen.add(v);\n      const ctor = isConstructor(v);\n      const [statics] = members(v, path);\n      let methods = [], getters = [];\n      if (ctor) {\n        let proto;\n        try { proto = v.prototype; } catch (e) {}\n        if (proto && typeof proto === 'object') {\n          [methods, getters] = members(proto, path + '.prototype');\n          // Subclasses (typed arrays, errors) inherit their methods from an\n          // intermediate prototype (%TypedArray%.prototype, Error.prototype).\n          let parent = null;\n          try { parent = Object.getPrototypeOf(proto); } catch (e) {}\n          if (parent && parent !== Object.prototype && parent !== Function.prototype) {\n            const [pm, pg] = members(parent, path + '.prototype');\n            methods = methods.concat(pm);\n            getters = getters.concat(pg);\n          }\n        }\n      }\n      out.push({p: path, k: ctor ? 'C' : 'F', a: v.length | 0, s: statics, m: methods, g: getters});\n      if (depth < 1) nested(path, v, depth);\n    } else if (t === 'object' && v !== null) {\n      seen.add(v);\n      const [statics, getters] = members(v, path);\n      out.push({p: path, k: 'N', a: 0, s: statics, m: [], g: getters});\n      if (depth < 2) nested(path, v, depth);\n    }\n  }\n  // A nested function is worth an entry of its own only if it is a class\n  // (uppercase name or a prototype with members); plain functions are\n  // already listed as statics of their namespace.\n  function isClassLike(f, name) {\n    if (!isConstructor(f)) return false;\n    const c = name.charCodeAt(0);\n    if (c >= 65 && c <= 90) return true;\n    try { return Object.getOwnPropertyNames(f.prototype).length > 1; } catch (e) { return false; }\n  }\n  function nested(path, v, depth) {\n    let names;\n    try { names = Object.getOwnPropertyNames(v); } catch (e) { return; }\n    for (const n of names) {\n      if (n === 'prototype' || n === 'constructor' || n === '__proto__') continue;\n      const p = path + '.' + n;\n      if (deny.has(p)) continue;\n      let d;\n      try { d = Object.getOwnPropertyDescriptor(v, n); } catch (e) { continue; }\n      if (!d || !('value' in d)) continue;\n      const w = d.value;\n      if (typeof w === 'object' && w !== null && !Array.isArray(w)) describe(p, w, depth + 1);\n      else if (typeof w === 'function' && isClassLike(w, n)) describe(p, w, depth + 1);\n    }\n  }\n  const globals = Object.getOwnPropertyNames(globalThis);\n  for (const n of globals) {\n    if (deny.has(n)) continue;\n    let d;\n    try { d = Object.getOwnPropertyDescriptor(globalThis, n); } catch (e) { continue; }\n    if (!d || !('value' in d)) continue;\n    describe(n, d.value, 0);\n  }\n  redline('REDLINE_PRINT', JSON.stringify(out));\n})();\n")
});

impl Environment {
    /// The hand-written model extended with the target's answer to
    /// introspection_script() (the JSON it printed on fuzzout). Returns nullptr
    /// with *error set if the JSON is unusable.
    pub unsafe fn with_discovered(json: *const basic_string<i8>, error: *mut basic_string<i8>) -> UniquePtrEnvironment {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        rt::scoped!(UniquePtrEnvironment, env = UniquePtrEnvironment::with_p(p));
        let read_members = WithDiscoveredClosure { env: &raw mut env };
        rt::object!(root = JsonValue::construct());
        // The target may have printed other things first; take the last line
        // that looks like a JSON array.
        let start = <basic_string<i8>>::rfind_str(json, c"\n[".as_ptr(), usize::MAX);
        let mut text = rt::room!(basic_string<i8>);
        if start == usize::MAX {
            <basic_string<i8>>::construct_copy(&raw mut text, json);
        } else {
            <basic_string<i8>>::substr(&raw mut text, json, start + 1, usize::MAX);
        }
        let _text = rt::guard(&raw mut text);
        if !JsonValue::parse(<basic_string<i8>>::to_string_view(&raw const text), root, error) {
            return UniquePtrEnvironment::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if !JsonValue::is_array(root) {
            <basic_string<i8>>::assign_str_2(error, c"introspection output is not a JSON array".as_ptr());
            return UniquePtrEnvironment::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let range = JsonValue::as_array(root);
        for item in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if !JsonValue::is_object(item) {
                continue;
            }
            rt::scoped!(DiscoveredApi, api = DiscoveredApi::new());
            {
                rt::temp!(t, basic_string<i8>);
                api.path = Self::intern(
                    env.arrow(),
                    <basic_string<i8>>::to_string_view({
                        JsonValue::get_string(
                            t.p(),
                            item,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"p".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            },
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: rt::EMPTY.as_ptr(),
                                __size: 0,
                                _of: std::marker::PhantomData,
                            },
                        );
                        t.live()
                    }),
                );
            }
            if api.path.empty() {
                continue;
            }
            rt::object!(
                basic_string<i8>,
                kind = JsonValue::get_string(
                    item,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"k".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"N".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData
                    }
                )
            );
            api.kind = if eq_str(kind, c"C".as_ptr()) {
                DiscoveredApiKind::Constructor
            } else if eq_str(kind, c"F".as_ptr()) {
                DiscoveredApiKind::Function
            } else {
                DiscoveredApiKind::Namespace
            };
            api.arity = JsonValue::get_int(
                item,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"a".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
                0,
            ) as i32;
            if api.arity < 0 || api.arity > 8 {
                api.arity = 1;
            }
            WithDiscoveredClosure::call(
                &raw const read_members,
                JsonValue::get(
                    item,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"s".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                &raw mut api.statics,
            );
            WithDiscoveredClosure::call(
                &raw const read_members,
                JsonValue::get(
                    item,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"m".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                &raw mut api.methods,
            );
            WithDiscoveredClosure::call(
                &raw const read_members,
                JsonValue::get(
                    item,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"g".as_ptr(),
                        __size: 1,
                        _of: std::marker::PhantomData,
                    },
                ),
                &raw mut api.getters,
            );
            // Namespaces without anything callable are useless to the generators.
            if matches!(api.kind, DiscoveredApiKind::Namespace)
                && VectorDiscoveredMember::empty(&raw const api.statics)
                && VectorDiscoveredMember::empty(&raw const api.getters)
            {
                continue;
            }
            VectorDiscoveredApi::push_back_move_move_6(&raw mut (*env.arrow()).discovered, &raw mut api);
        }
        if VectorDiscoveredApi::empty(&raw const (*env.arrow()).discovered) {
            <basic_string<i8>>::assign_str_2(error, c"introspection found no usable globals".as_ptr());
            return UniquePtrEnvironment::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // A static that the target also reported as a constructor of its own
        // (Intl.Locale, Temporal.PlainDate) needs `new`.
        let range_2 = &raw mut (*env.arrow()).discovered;
        for api in rt::each(VectorDiscoveredApi::begin(range_2).__i, VectorDiscoveredApi::end(range_2).__i) {
            for m in rt::each(
                VectorDiscoveredMember::begin(&raw mut (*api).statics).__i,
                VectorDiscoveredMember::end(&raw mut (*api).statics).__i,
            ) {
                let mut path = rt::room!(basic_string<i8>);
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    add_move_str(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_t(t.p(), (*api).path, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        c".".as_ptr(),
                    );
                    add_move_move(&raw mut path, t_2.live(), {
                        <basic_string<i8>>::construct_with_t(t_3.p(), (*m).name, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                }
                let _path = rt::guard(&raw mut path);
                let range_3 = &raw mut (*env.arrow()).discovered;
                for other in rt::each(VectorDiscoveredApi::begin(range_3).__i, VectorDiscoveredApi::end(range_3).__i) {
                    if matches!((*other).kind, DiscoveredApiKind::Constructor)
                        && eq((*other).path, <basic_string<i8>>::to_string_view(&raw const path))
                    {
                        (*m).constructor = true;
                        break;
                    }
                }
            }
        }
        UniquePtrEnvironment::new_move(&raw mut env)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithDiscoveredClosure {
    pub env: *mut UniquePtrEnvironment,
}

impl WithDiscoveredClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, array: *const JsonValue, out: *mut VectorDiscoveredMember) {
        if !JsonValue::is_array(array) {
            return;
        }
        let range = JsonValue::as_array(array);
        for item in rt::each(VectorJsonValue::begin_const(range).__i, VectorJsonValue::end_const(range).__i) {
            if JsonValue::is_string(item) {
                VectorDiscoveredMember::push_back_move_move_2(
                    out,
                    &mut DiscoveredMember {
                        name: Environment::intern(
                            (*(*this).env).arrow(),
                            <basic_string<i8>>::to_string_view(JsonValue::as_string(item)),
                        ),
                        arity: -1,
                        constructor: false,
                    },
                );
            } else if JsonValue::is_array(item)
                && VectorJsonValue::size(JsonValue::as_array(item)) == 2
                && JsonValue::is_string(VectorJsonValue::index_const(JsonValue::as_array(item), 0))
            {
                let arity = VectorJsonValue::index_const(JsonValue::as_array(item), 1);
                VectorDiscoveredMember::push_back_move_move_2(
                    out,
                    &mut DiscoveredMember {
                        name: Environment::intern(
                            (*(*this).env).arrow(),
                            <basic_string<i8>>::to_string_view(JsonValue::as_string(VectorJsonValue::index_const(
                                JsonValue::as_array(item),
                                0,
                            ))),
                        ),
                        arity: if JsonValue::is_number(arity) {
                            rt::f64_to_i32(JsonValue::as_number(arity))
                        } else {
                            1
                        },
                        constructor: false,
                    },
                );
            }
        }
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment.cc, experimental/redline/core/environment.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::builder::JsType;
use crate::include::v8_maybe::{AssignMove, Destroy, NewWithZone};
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::string::{add, add_str_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringViewStringView, vector};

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
    pub name: string_view,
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
            name: string_view::new(),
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
pub unsafe fn options(bag: string_view) -> ArgSpec {
    let mut a = make(ArgKind::Options, JsType::Object);
    a.name = bag;
    a
}

#[inline]
pub unsafe fn enum_(list: string_view) -> ArgSpec {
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
    pub name: string_view,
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
            name: string_view::new(),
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
    pub methods: vector<BuiltinFunction, allocator<BuiltinFunction>>,
    pub properties: vector<string_view, allocator<string_view>>,
    /// The properties that a store changes: data properties, not the getters
    /// of the prototype. Empty if the model does not know them.
    pub writable: vector<string_view, allocator<string_view>>,
}

impl BuiltinType {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            type_: (*other).type_,
            methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new_copy(&raw const (*other).methods),
            properties: vector::<string_view, allocator<string_view>>::new_copy(&raw const (*other).properties),
            writable: vector::<string_view, allocator<string_view>>::new_copy(&raw const (*other).writable),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            type_: (*other).type_,
            methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new_move(&raw mut (*other).methods),
            properties: vector::<string_view, allocator<string_view>>::new_move(&raw mut (*other).properties),
            writable: vector::<string_view, allocator<string_view>>::new_move(&raw mut (*other).writable),
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).type_ = (*other).type_;
        vector::<BuiltinFunction, allocator<BuiltinFunction>>::assign_x(
            &raw mut (*this).methods,
            &raw const (*other).methods,
        );
        vector::<string_view, allocator<string_view>>::assign_x(
            &raw mut (*this).properties,
            &raw const (*other).properties,
        );
        vector::<string_view, allocator<string_view>>::assign_x(
            &raw mut (*this).writable,
            &raw const (*other).writable,
        );
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).writable);
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).properties);
        vector::<BuiltinFunction, allocator<BuiltinFunction>>::destroy(&raw mut (*this).methods);
    }
}

rt::forward!(BuiltinType as NewWithZone<*const BuiltinType, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(BuiltinType as NewWithZone<*mut BuiltinType, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(BuiltinType as AssignMove<*const BuiltinType, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(BuiltinType as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for BuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinType) { BuiltinType::destroy(this) }
}

/// A global binding: constructor (Array, Map, ...), namespace (Math, JSON)
/// or function (parseInt).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinGlobal {
    pub name: string_view,
    /// type of the global itself
    pub type_: JsType,
    /// `new Name(...)` makes sense
    pub constructible: bool,
    /// type of `new Name()` / `Name()`
    pub instance_type: JsType,
    pub min_args: i32,
    pub max_args: i32,
    pub static_methods: vector<BuiltinFunction, allocator<BuiltinFunction>>,
    pub static_properties: vector<string_view, allocator<string_view>>,
    /// The parameters of `new Name(...)` (or of `Name(...)` for a function), if
    /// the model knows them. Empty if it knows only the arity.
    pub params: span<ArgSpec, *const ArgSpec>,
}

impl BuiltinGlobal {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            name: (*other).name,
            type_: (*other).type_,
            constructible: (*other).constructible,
            instance_type: (*other).instance_type,
            min_args: (*other).min_args,
            max_args: (*other).max_args,
            static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new_copy(
                &raw const (*other).static_methods,
            ),
            static_properties: vector::<string_view, allocator<string_view>>::new_copy(
                &raw const (*other).static_properties,
            ),
            params: (*other).params,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: (*other).name,
            type_: (*other).type_,
            constructible: (*other).constructible,
            instance_type: (*other).instance_type,
            min_args: (*other).min_args,
            max_args: (*other).max_args,
            static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new_move(
                &raw mut (*other).static_methods,
            ),
            static_properties: vector::<string_view, allocator<string_view>>::new_move(
                &raw mut (*other).static_properties,
            ),
            params: (*other).params,
        }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self {
        (*this).name = (*other).name;
        (*this).type_ = (*other).type_;
        (*this).constructible = (*other).constructible;
        (*this).instance_type = (*other).instance_type;
        (*this).min_args = (*other).min_args;
        (*this).max_args = (*other).max_args;
        vector::<BuiltinFunction, allocator<BuiltinFunction>>::assign_x(
            &raw mut (*this).static_methods,
            &raw const (*other).static_methods,
        );
        vector::<string_view, allocator<string_view>>::assign_x(
            &raw mut (*this).static_properties,
            &raw const (*other).static_properties,
        );
        (*this).params = (*other).params;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).static_properties);
        vector::<BuiltinFunction, allocator<BuiltinFunction>>::destroy(&raw mut (*this).static_methods);
    }
}

rt::forward!(BuiltinGlobal as NewWithZone<*const BuiltinGlobal, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(BuiltinGlobal as NewWithZone<*mut BuiltinGlobal, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(BuiltinGlobal as AssignMove<*const BuiltinGlobal, (), (), ()>: assign_move(this: *mut Self, other: *const Self) -> *mut Self = Self::assign);
rt::forward!(BuiltinGlobal as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for BuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinGlobal) { BuiltinGlobal::destroy(this) }
}

/// A named list of the strings that a builtin accepts for one parameter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumList {
    pub name: string_view,
    pub values: vector<string_view, allocator<string_view>>,
}

impl EnumList {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: (*other).name,
            values: vector::<string_view, allocator<string_view>>::new_move(&raw mut (*other).values),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).values);
    }
}

rt::forward!(EnumList as NewWithZone<*mut EnumList, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(EnumList as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for EnumList {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumList) { EnumList::destroy(this) }
}

/// One key of an options bag, with the kind of its value. A generated bag
/// always has the required keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionKey {
    pub key: string_view,
    pub value: ArgSpec,
    pub required: bool,
}

/// A named options bag: the keys that a builtin reads from an object
/// argument. A generated bag has at least `min_keys` of these keys.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptionsBag {
    pub name: string_view,
    pub keys: vector<OptionKey, allocator<OptionKey>>,
    pub min_keys: i32,
}

impl OptionsBag {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            name: (*other).name,
            keys: vector::<OptionKey, allocator<OptionKey>>::new_move(&raw mut (*other).keys),
            min_keys: (*other).min_keys,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<OptionKey, allocator<OptionKey>>::destroy(&raw mut (*this).keys);
    }
}

rt::forward!(OptionsBag as NewWithZone<*mut OptionsBag, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(OptionsBag as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for OptionsBag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionsBag) { OptionsBag::destroy(this) }
}

/// V8 runtime functions usable with --allow-natives-syntax --fuzzing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeFunction {
    pub name: string_view,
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
    pub name: string_view,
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
    pub path: string_view,
    pub kind: DiscoveredApiKind,
    /// for functions/constructors
    pub arity: i32,
    /// own function-valued properties
    pub statics: vector<DiscoveredMember, allocator<DiscoveredMember>>,
    /// prototype methods (constructors)
    pub methods: vector<DiscoveredMember, allocator<DiscoveredMember>>,
    /// prototype accessors
    pub getters: vector<DiscoveredMember, allocator<DiscoveredMember>>,
}

impl DiscoveredApi {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            path: string_view::new(),
            kind: DiscoveredApiKind::Namespace,
            arity: 0,
            statics: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new(),
            methods: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new(),
            getters: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            path: (*other).path,
            kind: (*other).kind,
            arity: (*other).arity,
            statics: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new_move(&raw mut (*other).statics),
            methods: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new_move(&raw mut (*other).methods),
            getters: vector::<DiscoveredMember, allocator<DiscoveredMember>>::new_move(&raw mut (*other).getters),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<DiscoveredMember, allocator<DiscoveredMember>>::destroy(&raw mut (*this).getters);
        vector::<DiscoveredMember, allocator<DiscoveredMember>>::destroy(&raw mut (*this).methods);
        vector::<DiscoveredMember, allocator<DiscoveredMember>>::destroy(&raw mut (*this).statics);
    }
}

rt::forward!(DiscoveredApi as NewWithZone<*mut DiscoveredApi, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(DiscoveredApi as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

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
    pub globals: vector<BuiltinGlobal, allocator<BuiltinGlobal>>,
    pub types: vector<BuiltinType, allocator<BuiltinType>>,
    pub natives: vector<NativeFunction, allocator<NativeFunction>>,
    pub property_names: vector<string_view, allocator<string_view>>,
    pub numbers: vector<f64, allocator<f64>>,
    pub strings: vector<string_view, allocator<string_view>>,
    pub regexps: VectorStringViewStringView,
    pub discovered: vector<DiscoveredApi, allocator<DiscoveredApi>>,
    /// Backing storage for the string_views of discovered entries.
    pub owned_strings: deque<string>,
    /// Backing storage for the parameter lists (spans) of the typed model.
    pub owned_params: deque<vector<ArgSpec, allocator<ArgSpec>>>,
    pub enums: vector<EnumList, allocator<EnumList>>,
    pub options: vector<OptionsBag, allocator<OptionsBag>>,
    pub discovered_signatures: vector<DiscoveredSignatureEntry, allocator<DiscoveredSignatureEntry>>,
}

impl Environment {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<DiscoveredSignatureEntry, allocator<DiscoveredSignatureEntry>>::destroy(
            &raw mut (*this).discovered_signatures,
        );
        vector::<OptionsBag, allocator<OptionsBag>>::destroy_2(&raw mut (*this).options);
        vector::<EnumList, allocator<EnumList>>::destroy_2(&raw mut (*this).enums);
        deque::<vector<ArgSpec, allocator<ArgSpec>>>::destroy_2::<21, 21>(&raw mut (*this).owned_params);
        deque::<string>::destroy_2::<21, 21>(&raw mut (*this).owned_strings);
        vector::<DiscoveredApi, allocator<DiscoveredApi>>::destroy_2(&raw mut (*this).discovered);
        VectorStringViewStringView::destroy(&raw mut (*this).regexps);
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).strings);
        vector::<f64, allocator<f64>>::destroy(&raw mut (*this).numbers);
        vector::<string_view, allocator<string_view>>::destroy(&raw mut (*this).property_names);
        vector::<NativeFunction, allocator<NativeFunction>>::destroy(&raw mut (*this).natives);
        vector::<BuiltinType, allocator<BuiltinType>>::destroy_2(&raw mut (*this).types);
        vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::destroy_2(&raw mut (*this).globals);
    }
}

rt::forward!(Environment as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

/// A signature for a discovered path that the static model does not
/// cover (d8.test, the base64 methods of Uint8Array, ...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscoveredSignatureEntry {
    pub path: string_view,
    pub member: string_view,
    pub prototype: bool,
    pub function: BuiltinFunction,
}

impl Environment {
    #[inline]
    pub unsafe fn globals(this: *const Self) -> *const vector<BuiltinGlobal, allocator<BuiltinGlobal>> {
        &raw const (*this).globals
    }

    #[inline]
    pub unsafe fn natives(this: *const Self) -> *const vector<NativeFunction, allocator<NativeFunction>> {
        &raw const (*this).natives
    }

    #[inline]
    pub unsafe fn discovered(this: *const Self) -> *const vector<DiscoveredApi, allocator<DiscoveredApi>> {
        &raw const (*this).discovered
    }

    /// Common property names for synthesized objects/accesses.
    #[inline]
    pub unsafe fn property_names(this: *const Self) -> *const vector<string_view, allocator<string_view>> {
        &raw const (*this).property_names
    }

    /// Interesting numbers, strings and regexps.
    #[inline]
    pub unsafe fn numbers(this: *const Self) -> *const vector<f64, allocator<f64>> { &raw const (*this).numbers }

    #[inline]
    pub unsafe fn strings(this: *const Self) -> *const vector<string_view, allocator<string_view>> {
        &raw const (*this).strings
    }

    #[inline]
    pub unsafe fn regexps(this: *const Self) -> *const VectorStringViewStringView { &raw const (*this).regexps }
}

pub unsafe fn f(
    name: string_view,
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
        (*this).globals = vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::new();
        (*this).types = vector::<BuiltinType, allocator<BuiltinType>>::new();
        (*this).natives = vector::<NativeFunction, allocator<NativeFunction>>::new();
        (*this).property_names = vector::<string_view, allocator<string_view>>::new();
        (*this).numbers = vector::<f64, allocator<f64>>::new();
        (*this).strings = vector::<string_view, allocator<string_view>>::new();
        (*this).regexps = VectorStringViewStringView::new();
        (*this).discovered = vector::<DiscoveredApi, allocator<DiscoveredApi>>::new();
        (*this).owned_strings = deque::<string>::new();
        (*this).owned_params = deque::<vector<ArgSpec, allocator<ArgSpec>>>::new();
        (*this).enums = vector::<EnumList, allocator<EnumList>>::new();
        (*this).options = vector::<OptionsBag, allocator<OptionsBag>>::new();
        (*this).discovered_signatures = vector::<DiscoveredSignatureEntry, allocator<DiscoveredSignatureEntry>>::new();
        // --- values by type -------------------------------------------------------
        // No resize() and grow(): they throw for the buffers that are not
        // resizable. The ResizableBuffer generator calls them on buffers
        // that are.
        {
            let mut t = rt::room!([string_view; 4]);
            let mut t_2 = rt::room!([string_view; 3]);
            let mut t_4 = rt::room!([string_view; 13]);
            let mut t_6 = rt::room!([string_view; 3]);
            let mut t_10 = rt::room!([string_view; 3]);
            let mut t_12 = rt::room!([string_view; 5]);
            let mut t_14 = rt::room!([string_view; 1]);
            let mut t_16 = rt::room!([string_view; 1]);
            let mut t_18 = rt::room!([string_view; 6]);
            let mut t_20 = rt::room!([string_view; 5]);
            let mut t_23 = rt::room!([string_view; 3]);
            let mut t_25 = rt::room!([string_view; 1]);
            rt::temp!(t_28, [BuiltinType; 16]);
            let a = t_28.p() as *mut BuiltinType;
            let mut t_3: [BuiltinFunction; 35] = [
                f(string_view::of(c"push"), 0, 3, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"pop"), 0, 0, JsType::Unknown, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"shift"), 0, 0, JsType::Unknown, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"unshift"), 0, 3, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"slice"), 0, 2, JsType::Array, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"splice"), 1, 3, JsType::Array, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"concat"), 0, 2, JsType::Array, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"join"), 0, 1, JsType::String, JsType::String, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"reverse"), 0, 0, JsType::Array, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"sort"), 0, 1, JsType::Array, JsType::Function, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"indexOf"), 1, 2, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"includes"),
                    1,
                    2,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"map"), 1, 2, JsType::Array, JsType::Function, JsType::Object, JsType::Unknown),
                f(string_view::of(c"filter"), 1, 2, JsType::Array, JsType::Function, JsType::Object, JsType::Unknown),
                f(
                    string_view::of(c"forEach"),
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"reduce"),
                    1,
                    2,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"some"), 1, 2, JsType::Boolean, JsType::Function, JsType::Object, JsType::Unknown),
                f(string_view::of(c"every"), 1, 2, JsType::Boolean, JsType::Function, JsType::Object, JsType::Unknown),
                f(string_view::of(c"find"), 1, 2, JsType::Unknown, JsType::Function, JsType::Object, JsType::Unknown),
                f(
                    string_view::of(c"findIndex"),
                    1,
                    2,
                    JsType::Number,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"findLast"),
                    1,
                    2,
                    JsType::Unknown,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"findLastIndex"),
                    1,
                    2,
                    JsType::Number,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(string_view::of(c"fill"), 1, 3, JsType::Array, JsType::Unknown, JsType::Number, JsType::Number),
                f(string_view::of(c"flat"), 0, 1, JsType::Array, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"flatMap"), 1, 2, JsType::Array, JsType::Function, JsType::Object, JsType::Unknown),
                f(string_view::of(c"at"), 1, 1, JsType::Unknown, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"keys"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"values"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"entries"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"copyWithin"), 2, 3, JsType::Array, JsType::Number, JsType::Number, JsType::Unknown),
                f(
                    string_view::of(c"lastIndexOf"),
                    1,
                    1,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toSorted"),
                    0,
                    1,
                    JsType::Array,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toReversed"),
                    0,
                    0,
                    JsType::Array,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"with"), 2, 2, JsType::Array, JsType::Number, JsType::Unknown, JsType::Unknown),
            ];
            *a =
                BuiltinType {
                    type_: JsType::Array,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_3),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t = [
                                string_view::of(c"length"),
                                string_view::of(c"0"),
                                string_view::of(c"1"),
                                string_view::of(c"constructor"),
                            ];
                            &raw const t
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_5: [BuiltinFunction; 29] = [
                f(string_view::of(c"charAt"), 1, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"charCodeAt"),
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"codePointAt"),
                    1,
                    1,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"concat"), 1, 2, JsType::String, JsType::String, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"indexOf"), 1, 2, JsType::Number, JsType::String, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"includes"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"startsWith"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"endsWith"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"slice"), 1, 2, JsType::String, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"substring"), 1, 2, JsType::String, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"substr"), 1, 2, JsType::String, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"split"), 0, 2, JsType::Array, JsType::String, JsType::Number, JsType::Unknown),
                f(string_view::of(c"replace"), 2, 2, JsType::String, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"replaceAll"),
                    2,
                    2,
                    JsType::String,
                    JsType::String,
                    JsType::String,
                    JsType::Unknown,
                ),
                f(string_view::of(c"repeat"), 1, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"padStart"), 1, 2, JsType::String, JsType::Number, JsType::String, JsType::Unknown),
                f(string_view::of(c"padEnd"), 1, 2, JsType::String, JsType::Number, JsType::String, JsType::Unknown),
                f(string_view::of(c"trim"), 0, 0, JsType::String, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"toUpperCase"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toLowerCase"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"at"), 1, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"match"), 1, 1, JsType::Unknown, JsType::RegExp, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"matchAll"), 1, 1, JsType::Object, JsType::RegExp, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"search"), 1, 1, JsType::Number, JsType::RegExp, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"localeCompare"),
                    1,
                    1,
                    JsType::Number,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"normalize"),
                    0,
                    1,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"valueOf"), 0, 0, JsType::String, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"toString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"isWellFormed"),
                    0,
                    0,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(1) =
                BuiltinType {
                    type_: JsType::String,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_5),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_2 = [string_view::of(c"length"), string_view::of(c"0"), string_view::of(c"constructor")];
                            &raw const t_2
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_7: [BuiltinFunction; 5] = [
                f(string_view::of(c"toString"), 0, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"toFixed"), 0, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"toPrecision"),
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toExponential"),
                    0,
                    1,
                    JsType::String,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"valueOf"), 0, 0, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
            ];
            *a.add(2) = BuiltinType {
                type_: JsType::Number,
                methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of(&raw const t_7),
                ),
                properties: vector::<string_view, allocator<string_view>>::new(),
                writable: vector::<string_view, allocator<string_view>>::new(),
            };
            let mut t_8: [BuiltinFunction; 2] = [
                f(string_view::of(c"toString"), 0, 1, JsType::String, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"valueOf"), 0, 0, JsType::BigInt, JsType::Unknown, JsType::Unknown, JsType::Unknown),
            ];
            *a.add(3) = BuiltinType {
                type_: JsType::BigInt,
                methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of(&raw const t_8),
                ),
                properties: vector::<string_view, allocator<string_view>>::new(),
                writable: vector::<string_view, allocator<string_view>>::new(),
            };
            let mut t_9: [BuiltinFunction; 5] = [
                f(
                    string_view::of(c"hasOwnProperty"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"valueOf"),
                    0,
                    0,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"isPrototypeOf"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"propertyIsEnumerable"),
                    1,
                    1,
                    JsType::Boolean,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(4) =
                BuiltinType {
                    type_: JsType::Object,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_9),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_4 = [
                                string_view::of(c"a"),
                                string_view::of(c"b"),
                                string_view::of(c"c"),
                                string_view::of(c"x"),
                                string_view::of(c"y"),
                                string_view::of(c"length"),
                                string_view::of(c"constructor"),
                                string_view::of(c"__proto__"),
                                string_view::of(c"valueOf"),
                                string_view::of(c"toString"),
                                string_view::of(c"0"),
                                string_view::of(c"1"),
                                string_view::of(c"name"),
                            ];
                            &raw const t_4
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_11: [BuiltinFunction; 4] = [
                f(string_view::of(c"call"), 0, 3, JsType::Unknown, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"apply"), 0, 2, JsType::Unknown, JsType::Unknown, JsType::Array, JsType::Unknown),
                f(string_view::of(c"bind"), 0, 2, JsType::Function, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"toString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(5) =
                BuiltinType {
                    type_: JsType::Function,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_11),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_6 = [string_view::of(c"length"), string_view::of(c"name"), string_view::of(c"prototype")];
                            &raw const t_6
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_13: [BuiltinFunction; 1] = [f(
                string_view::of(c"toString"),
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            *a.add(6) = BuiltinType {
                type_: JsType::Class,
                methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of(&raw const t_13),
                ),
                properties: vector::<string_view, allocator<string_view>>::from_initializer_list(initializer_list::<
                    string_view,
                >::of(
                    {
                    t_10 = [string_view::of(c"prototype"), string_view::of(c"name"), string_view::of(c"length")];
                    &raw const t_10
                }
                )),
                writable: vector::<string_view, allocator<string_view>>::new(),
            };
            let mut t_15: [BuiltinFunction; 3] = [
                f(string_view::of(c"test"), 1, 1, JsType::Boolean, JsType::String, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"exec"), 1, 1, JsType::Unknown, JsType::String, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"toString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(7) =
                BuiltinType {
                    type_: JsType::RegExp,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_15),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_12 = [
                                string_view::of(c"lastIndex"),
                                string_view::of(c"source"),
                                string_view::of(c"flags"),
                                string_view::of(c"global"),
                                string_view::of(c"sticky"),
                            ];
                            &raw const t_12
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_17: [BuiltinFunction; 9] = [
                f(string_view::of(c"get"), 1, 1, JsType::Unknown, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"set"), 2, 2, JsType::Map, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"has"), 1, 1, JsType::Boolean, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"delete"), 1, 1, JsType::Boolean, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"clear"), 0, 0, JsType::Nullish, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"keys"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"values"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"entries"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"forEach"),
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
            ];
            *a.add(8) =
                BuiltinType {
                    type_: JsType::Map,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_17),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_14 = [string_view::of(c"size")];
                            &raw const t_14
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_19: [BuiltinFunction; 8] = [
                f(string_view::of(c"add"), 1, 1, JsType::Set, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"has"), 1, 1, JsType::Boolean, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"delete"), 1, 1, JsType::Boolean, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"clear"), 0, 0, JsType::Nullish, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"values"), 0, 0, JsType::Object, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"forEach"),
                    1,
                    2,
                    JsType::Nullish,
                    JsType::Function,
                    JsType::Object,
                    JsType::Unknown,
                ),
                f(string_view::of(c"union"), 1, 1, JsType::Set, JsType::Set, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"intersection"), 1, 1, JsType::Set, JsType::Set, JsType::Unknown, JsType::Unknown),
            ];
            *a.add(9) =
                BuiltinType {
                    type_: JsType::Set,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_19),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_16 = [string_view::of(c"size")];
                            &raw const t_16
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_21: [BuiltinFunction; 3] = [
                f(string_view::of(c"then"), 1, 2, JsType::Promise, JsType::Function, JsType::Function, JsType::Unknown),
                f(string_view::of(c"catch"), 1, 1, JsType::Promise, JsType::Function, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"finally"),
                    1,
                    1,
                    JsType::Promise,
                    JsType::Function,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(10) = BuiltinType {
                type_: JsType::Promise,
                methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of(&raw const t_21),
                ),
                properties: vector::<string_view, allocator<string_view>>::new(),
                writable: vector::<string_view, allocator<string_view>>::new(),
            };
            let mut t_22: [BuiltinFunction; 11] = [
                f(string_view::of(c"fill"), 1, 3, JsType::TypedArray, JsType::Number, JsType::Number, JsType::Number),
                f(string_view::of(c"set"), 1, 2, JsType::Nullish, JsType::Array, JsType::Number, JsType::Unknown),
                f(
                    string_view::of(c"subarray"),
                    0,
                    2,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(string_view::of(c"slice"), 0, 2, JsType::TypedArray, JsType::Number, JsType::Number, JsType::Unknown),
                f(string_view::of(c"map"), 1, 2, JsType::TypedArray, JsType::Function, JsType::Object, JsType::Unknown),
                f(
                    string_view::of(c"sort"),
                    0,
                    1,
                    JsType::TypedArray,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"indexOf"), 1, 1, JsType::Number, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"join"), 0, 1, JsType::String, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"reverse"),
                    0,
                    0,
                    JsType::TypedArray,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"at"), 1, 1, JsType::Number, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"copyWithin"),
                    2,
                    3,
                    JsType::TypedArray,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
            ];
            *a.add(11) =
                BuiltinType {
                    type_: JsType::TypedArray,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_22),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_18 = [
                                string_view::of(c"length"),
                                string_view::of(c"byteLength"),
                                string_view::of(c"byteOffset"),
                                string_view::of(c"buffer"),
                                string_view::of(c"0"),
                                string_view::of(c"1"),
                            ];
                            &raw const t_18
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_24: [BuiltinFunction; 2] = [
                f(
                    string_view::of(c"slice"),
                    0,
                    2,
                    JsType::ArrayBuffer,
                    JsType::Number,
                    JsType::Number,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"transfer"),
                    0,
                    1,
                    JsType::ArrayBuffer,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
            ];
            *a.add(12) =
                BuiltinType {
                    type_: JsType::ArrayBuffer,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_24),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_20 = [
                                string_view::of(c"byteLength"),
                                string_view::of(c"maxByteLength"),
                                string_view::of(c"resizable"),
                                string_view::of(c"detached"),
                                string_view::of(c"growable"),
                            ];
                            &raw const t_20
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let mut t_26: [BuiltinFunction; 5] = [
                f(string_view::of(c"getTime"), 0, 0, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
                f(
                    string_view::of(c"getFullYear"),
                    0,
                    0,
                    JsType::Number,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(
                    string_view::of(c"toISOString"),
                    0,
                    0,
                    JsType::String,
                    JsType::Unknown,
                    JsType::Unknown,
                    JsType::Unknown,
                ),
                f(string_view::of(c"setTime"), 1, 1, JsType::Number, JsType::Number, JsType::Unknown, JsType::Unknown),
                f(string_view::of(c"valueOf"), 0, 0, JsType::Number, JsType::Unknown, JsType::Unknown, JsType::Unknown),
            ];
            *a.add(13) = BuiltinType {
                type_: JsType::Date,
                methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of(&raw const t_26),
                ),
                properties: vector::<string_view, allocator<string_view>>::new(),
                writable: vector::<string_view, allocator<string_view>>::new(),
            };
            let mut t_27: [BuiltinFunction; 1] = [f(
                string_view::of(c"toString"),
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            *a.add(14) =
                BuiltinType {
                    type_: JsType::Error,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_27),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_23 = [string_view::of(c"message"), string_view::of(c"name"), string_view::of(c"stack")];
                            &raw const t_23
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            let t_29: [BuiltinFunction; 1] = [f(
                string_view::of(c"toString"),
                0,
                0,
                JsType::String,
                JsType::Unknown,
                JsType::Unknown,
                JsType::Unknown,
            )];
            *a.add(15) =
                BuiltinType {
                    type_: JsType::Symbol,
                    methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                        initializer_list::<BuiltinFunction>::of(&raw const t_29),
                    ),
                    properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                        initializer_list::<string_view>::of({
                            t_25 = [string_view::of(c"description")];
                            &raw const t_25
                        }),
                    ),
                    writable: vector::<string_view, allocator<string_view>>::new(),
                };
            vector::<BuiltinType, allocator<BuiltinType>>::assign_initializer_list_initializer_list_2(
                &raw mut (*this).types,
                initializer_list::<BuiltinType>::of(t_28.live()),
            );
        }
        // A store to a getter of a prototype does nothing (or throws in strict
        // code). These properties are data properties that a store changes.
        for type_ in rt::each(
            vector::<BuiltinType, allocator<BuiltinType>>::begin_mut(&raw mut (*this).types).__i,
            vector::<BuiltinType, allocator<BuiltinType>>::end_mut(&raw mut (*this).types).__i,
        ) {
            match (*type_).type_ {
                JsType::Array => {
                    vector::<string_view, allocator<string_view>>::assign_initializer_list(
                        &raw mut (*type_).writable,
                        initializer_list::of(&[
                            string_view::of(c"length"),
                            string_view::of(c"0"),
                            string_view::of(c"1"),
                        ]),
                    );
                }
                JsType::RegExp => {
                    vector::<string_view, allocator<string_view>>::assign_initializer_list(
                        &raw mut (*type_).writable,
                        initializer_list::of(&[string_view::of(c"lastIndex")]),
                    );
                }
                JsType::TypedArray => {
                    vector::<string_view, allocator<string_view>>::assign_initializer_list(
                        &raw mut (*type_).writable,
                        initializer_list::of(&[string_view::of(c"0"), string_view::of(c"1")]),
                    );
                }
                JsType::Function => {
                    vector::<string_view, allocator<string_view>>::assign_initializer_list(
                        &raw mut (*type_).writable,
                        initializer_list::of(&[string_view::of(c"prototype")]),
                    );
                }
                JsType::Error => {
                    vector::<string_view, allocator<string_view>>::assign_initializer_list(
                        &raw mut (*type_).writable,
                        initializer_list::of(&[string_view::of(c"message"), string_view::of(c"name")]),
                    );
                }
                _ => {}
            }
        }
        // --- globals --------------------------------------------------------------
        {
            let mut t = rt::room!([BuiltinFunction; 18]);
            let mut t_2 = rt::room!([string_view; 1]);
            let mut t_3 = rt::room!([BuiltinFunction; 3]);
            let mut t_4 = rt::room!([string_view; 1]);
            let mut t_5 = rt::room!([string_view; 1]);
            let mut t_6 = rt::room!([BuiltinFunction; 3]);
            let mut t_7 = rt::room!([string_view; 1]);
            let mut t_8 = rt::room!([BuiltinFunction; 6]);
            let mut t_9 = rt::room!([string_view; 8]);
            let mut t_10 = rt::room!([BuiltinFunction; 1]);
            let mut t_11 = rt::room!([string_view; 12]);
            let mut t_12 = rt::room!([BuiltinFunction; 2]);
            let mut t_13 = rt::room!([BuiltinFunction; 22]);
            let mut t_14 = rt::room!([string_view; 4]);
            let mut t_15 = rt::room!([BuiltinFunction; 3]);
            let mut t_16 = rt::room!([BuiltinFunction; 10]);
            let mut t_17 = rt::room!([BuiltinFunction; 1]);
            let mut t_18 = rt::room!([BuiltinFunction; 8]);
            let mut t_19 = rt::room!([BuiltinFunction; 1]);
            let mut t_20 = rt::room!([BuiltinFunction; 1]);
            let mut t_21 = rt::room!([BuiltinFunction; 1]);
            let mut t_22 = rt::room!([BuiltinFunction; 2]);
            let mut t_23 = rt::room!([string_view; 1]);
            let mut t_24 = rt::room!([BuiltinFunction; 1]);
            let mut t_25 = rt::room!([BuiltinFunction; 4]);
            let mut t_26 = rt::room!([BuiltinFunction; 1]);
            let mut t_27 = rt::room!([string_view; 1]);
            rt::temp!(t_28, [BuiltinGlobal; 50]);
            let a = t_28.p() as *mut BuiltinGlobal;
            *a = BuiltinGlobal {
                name: string_view::of(c"Object"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t = [
                            f(
                                string_view::of(c"keys"),
                                1,
                                1,
                                JsType::Array,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"values"),
                                1,
                                1,
                                JsType::Array,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"entries"),
                                1,
                                1,
                                JsType::Array,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"assign"),
                                1,
                                3,
                                JsType::Object,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"freeze"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"seal"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"preventExtensions"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"isFrozen"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"create"),
                                1,
                                2,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"getPrototypeOf"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"setPrototypeOf"),
                                2,
                                2,
                                JsType::Object,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"defineProperty"),
                                3,
                                3,
                                JsType::Object,
                                JsType::Object,
                                JsType::String,
                                JsType::Object,
                            ),
                            f(
                                string_view::of(c"getOwnPropertyNames"),
                                1,
                                1,
                                JsType::Array,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"getOwnPropertyDescriptor"),
                                2,
                                2,
                                JsType::Object,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"fromEntries"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"groupBy"),
                                2,
                                2,
                                JsType::Object,
                                JsType::Array,
                                JsType::Function,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"is"),
                                2,
                                2,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"hasOwn"),
                                2,
                                2,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_2 = [string_view::of(c"prototype")];
                        &raw const t_2
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(1) = BuiltinGlobal {
                name: string_view::of(c"Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Array,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_3 = [
                            f(
                                string_view::of(c"from"),
                                1,
                                2,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Function,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"of"),
                                0,
                                3,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"isArray"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_3
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_4 = [string_view::of(c"prototype")];
                        &raw const t_4
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(2) = BuiltinGlobal {
                name: string_view::of(c"Function"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Function,
                min_args: 0,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_5 = [string_view::of(c"prototype")];
                        &raw const t_5
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(3) = BuiltinGlobal {
                name: string_view::of(c"String"),
                type_: JsType::Class,
                constructible: false,
                instance_type: JsType::String,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_6 = [
                            f(
                                string_view::of(c"fromCharCode"),
                                0,
                                3,
                                JsType::String,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"fromCodePoint"),
                                0,
                                2,
                                JsType::String,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"raw"),
                                1,
                                1,
                                JsType::String,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_6
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_7 = [string_view::of(c"prototype")];
                        &raw const t_7
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(4) = BuiltinGlobal {
                name: string_view::of(c"Number"),
                type_: JsType::Class,
                constructible: false,
                instance_type: JsType::Number,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_8 = [
                            f(
                                string_view::of(c"isInteger"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"isSafeInteger"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"isNaN"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"isFinite"),
                                1,
                                1,
                                JsType::Boolean,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"parseFloat"),
                                1,
                                1,
                                JsType::Number,
                                JsType::String,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"parseInt"),
                                1,
                                2,
                                JsType::Number,
                                JsType::String,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_8
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_9 = [
                            string_view::of(c"MAX_SAFE_INTEGER"),
                            string_view::of(c"MIN_SAFE_INTEGER"),
                            string_view::of(c"MAX_VALUE"),
                            string_view::of(c"MIN_VALUE"),
                            string_view::of(c"EPSILON"),
                            string_view::of(c"NaN"),
                            string_view::of(c"POSITIVE_INFINITY"),
                            string_view::of(c"NEGATIVE_INFINITY"),
                        ];
                        &raw const t_9
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(5) = BuiltinGlobal {
                name: string_view::of(c"Boolean"),
                type_: JsType::Class,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(6) = BuiltinGlobal {
                name: string_view::of(c"Symbol"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Symbol,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_10 = [f(
                            string_view::of(c"for"),
                            1,
                            1,
                            JsType::Symbol,
                            JsType::String,
                            JsType::Unknown,
                            JsType::Unknown,
                        )];
                        &raw const t_10
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_11 = [
                            string_view::of(c"iterator"),
                            string_view::of(c"asyncIterator"),
                            string_view::of(c"hasInstance"),
                            string_view::of(c"toPrimitive"),
                            string_view::of(c"toStringTag"),
                            string_view::of(c"species"),
                            string_view::of(c"isConcatSpreadable"),
                            string_view::of(c"match"),
                            string_view::of(c"replace"),
                            string_view::of(c"split"),
                            string_view::of(c"unscopables"),
                            string_view::of(c"dispose"),
                        ];
                        &raw const t_11
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(7) = BuiltinGlobal {
                name: string_view::of(c"BigInt"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::BigInt,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_12 = [
                            f(
                                string_view::of(c"asIntN"),
                                2,
                                2,
                                JsType::BigInt,
                                JsType::Number,
                                JsType::BigInt,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"asUintN"),
                                2,
                                2,
                                JsType::BigInt,
                                JsType::Number,
                                JsType::BigInt,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_12
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(8) = BuiltinGlobal {
                name: string_view::of(c"Math"),
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_13 = [
                            f(
                                string_view::of(c"abs"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"floor"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"ceil"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"round"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"trunc"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"sign"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"sqrt"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"cbrt"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"pow"),
                                2,
                                2,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"max"),
                                0,
                                3,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"min"),
                                0,
                                3,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"random"),
                                0,
                                0,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"sin"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"cos"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"atan2"),
                                2,
                                2,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"log"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"exp"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"imul"),
                                2,
                                2,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"clz32"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"fround"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"hypot"),
                                0,
                                3,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"f16round"),
                                1,
                                1,
                                JsType::Number,
                                JsType::Number,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_13
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_14 = [
                            string_view::of(c"PI"),
                            string_view::of(c"E"),
                            string_view::of(c"LN2"),
                            string_view::of(c"SQRT2"),
                        ];
                        &raw const t_14
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(9) = BuiltinGlobal {
                name: string_view::of(c"JSON"),
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_15 = [
                            f(
                                string_view::of(c"stringify"),
                                1,
                                3,
                                JsType::String,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"parse"),
                                1,
                                2,
                                JsType::Unknown,
                                JsType::String,
                                JsType::Function,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"rawJSON"),
                                1,
                                1,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_15
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(10) = BuiltinGlobal {
                name: string_view::of(c"Reflect"),
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_16 = [
                            f(
                                string_view::of(c"get"),
                                2,
                                3,
                                JsType::Unknown,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"set"),
                                3,
                                3,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"has"),
                                2,
                                2,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"ownKeys"),
                                1,
                                1,
                                JsType::Array,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"apply"),
                                3,
                                3,
                                JsType::Unknown,
                                JsType::Function,
                                JsType::Unknown,
                                JsType::Array,
                            ),
                            f(
                                string_view::of(c"construct"),
                                2,
                                3,
                                JsType::Object,
                                JsType::Class,
                                JsType::Array,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"defineProperty"),
                                3,
                                3,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::String,
                                JsType::Object,
                            ),
                            f(
                                string_view::of(c"deleteProperty"),
                                2,
                                2,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::String,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"getPrototypeOf"),
                                1,
                                1,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"setPrototypeOf"),
                                2,
                                2,
                                JsType::Boolean,
                                JsType::Object,
                                JsType::Object,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_16
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(11) = BuiltinGlobal {
                name: string_view::of(c"Map"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Map,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_17 = [f(
                            string_view::of(c"groupBy"),
                            2,
                            2,
                            JsType::Map,
                            JsType::Array,
                            JsType::Function,
                            JsType::Unknown,
                        )];
                        &raw const t_17
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(12) = BuiltinGlobal {
                name: string_view::of(c"Set"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Set,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(13) = BuiltinGlobal {
                name: string_view::of(c"WeakMap"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakMap,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(14) = BuiltinGlobal {
                name: string_view::of(c"WeakSet"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakSet,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(15) = BuiltinGlobal {
                name: string_view::of(c"WeakRef"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::WeakRef,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(16) = BuiltinGlobal {
                name: string_view::of(c"FinalizationRegistry"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::FinalizationRegistry,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(17) = BuiltinGlobal {
                name: string_view::of(c"Promise"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Promise,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_18 = [
                            f(
                                string_view::of(c"resolve"),
                                0,
                                1,
                                JsType::Promise,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"reject"),
                                0,
                                1,
                                JsType::Promise,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"all"),
                                1,
                                1,
                                JsType::Promise,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"allSettled"),
                                1,
                                1,
                                JsType::Promise,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"race"),
                                1,
                                1,
                                JsType::Promise,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"any"),
                                1,
                                1,
                                JsType::Promise,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"withResolvers"),
                                0,
                                0,
                                JsType::Object,
                                JsType::Unknown,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"try"),
                                1,
                                2,
                                JsType::Promise,
                                JsType::Function,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                        ];
                        &raw const t_18
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(18) = BuiltinGlobal {
                name: string_view::of(c"RegExp"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::RegExp,
                min_args: 1,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(19) = BuiltinGlobal {
                name: string_view::of(c"Date"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Date,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_19 = [f(
                            string_view::of(c"now"),
                            0,
                            0,
                            JsType::Number,
                            JsType::Unknown,
                            JsType::Unknown,
                            JsType::Unknown,
                        )];
                        &raw const t_19
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(20) = BuiltinGlobal {
                name: string_view::of(c"Error"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Error,
                min_args: 0,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_20 = [f(
                            string_view::of(c"captureStackTrace"),
                            1,
                            1,
                            JsType::Nullish,
                            JsType::Object,
                            JsType::Unknown,
                            JsType::Unknown,
                        )];
                        &raw const t_20
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(21) = BuiltinGlobal {
                name: string_view::of(c"TypeError"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Error,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(22) = BuiltinGlobal {
                name: string_view::of(c"RangeError"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Error,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(23) = BuiltinGlobal {
                name: string_view::of(c"ArrayBuffer"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::ArrayBuffer,
                min_args: 1,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_21 = [f(
                            string_view::of(c"isView"),
                            1,
                            1,
                            JsType::Boolean,
                            JsType::Unknown,
                            JsType::Unknown,
                            JsType::Unknown,
                        )];
                        &raw const t_21
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(24) = BuiltinGlobal {
                name: string_view::of(c"SharedArrayBuffer"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::SharedArrayBuffer,
                min_args: 1,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(25) = BuiltinGlobal {
                name: string_view::of(c"DataView"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::DataView,
                min_args: 1,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(26) = BuiltinGlobal {
                name: string_view::of(c"Uint8Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_22 = [
                            f(
                                string_view::of(c"from"),
                                1,
                                1,
                                JsType::TypedArray,
                                JsType::Array,
                                JsType::Unknown,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"of"),
                                0,
                                3,
                                JsType::TypedArray,
                                JsType::Number,
                                JsType::Number,
                                JsType::Number,
                            ),
                        ];
                        &raw const t_22
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_23 = [string_view::of(c"BYTES_PER_ELEMENT")];
                        &raw const t_23
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(27) = BuiltinGlobal {
                name: string_view::of(c"Int8Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(28) = BuiltinGlobal {
                name: string_view::of(c"Uint8ClampedArray"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(29) = BuiltinGlobal {
                name: string_view::of(c"Int16Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(30) = BuiltinGlobal {
                name: string_view::of(c"Uint16Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(31) = BuiltinGlobal {
                name: string_view::of(c"Int32Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(32) = BuiltinGlobal {
                name: string_view::of(c"Uint32Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(33) = BuiltinGlobal {
                name: string_view::of(c"Float32Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(34) = BuiltinGlobal {
                name: string_view::of(c"Float64Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(35) = BuiltinGlobal {
                name: string_view::of(c"BigInt64Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(36) = BuiltinGlobal {
                name: string_view::of(c"BigUint64Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(37) = BuiltinGlobal {
                name: string_view::of(c"Float16Array"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::TypedArray,
                min_args: 0,
                max_args: 3,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(38) = BuiltinGlobal {
                name: string_view::of(c"Proxy"),
                type_: JsType::Class,
                constructible: true,
                instance_type: JsType::Object,
                min_args: 2,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_24 = [f(
                            string_view::of(c"revocable"),
                            2,
                            2,
                            JsType::Object,
                            JsType::Object,
                            JsType::Object,
                            JsType::Unknown,
                        )];
                        &raw const t_24
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(39) = BuiltinGlobal {
                name: string_view::of(c"Atomics"),
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_25 = [
                            f(
                                string_view::of(c"add"),
                                3,
                                3,
                                JsType::Number,
                                JsType::TypedArray,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"load"),
                                2,
                                2,
                                JsType::Number,
                                JsType::TypedArray,
                                JsType::Number,
                                JsType::Unknown,
                            ),
                            f(
                                string_view::of(c"store"),
                                3,
                                3,
                                JsType::Number,
                                JsType::TypedArray,
                                JsType::Number,
                                JsType::Number,
                            ),
                            f(
                                string_view::of(c"compareExchange"),
                                4,
                                4,
                                JsType::Number,
                                JsType::TypedArray,
                                JsType::Number,
                                JsType::Number,
                            ),
                        ];
                        &raw const t_25
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(40) = BuiltinGlobal {
                name: string_view::of(c"Iterator"),
                type_: JsType::Class,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::from_initializer_list(
                    initializer_list::<BuiltinFunction>::of({
                        t_26 = [f(
                            string_view::of(c"from"),
                            1,
                            1,
                            JsType::Object,
                            JsType::Unknown,
                            JsType::Unknown,
                            JsType::Unknown,
                        )];
                        &raw const t_26
                    }),
                ),
                static_properties: vector::<string_view, allocator<string_view>>::from_initializer_list(
                    initializer_list::<string_view>::of({
                        t_27 = [string_view::of(c"prototype")];
                        &raw const t_27
                    }),
                ),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(41) = BuiltinGlobal {
                name: string_view::of(c"globalThis"),
                type_: JsType::Object,
                constructible: false,
                instance_type: JsType::Object,
                min_args: 0,
                max_args: 0,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(42) = BuiltinGlobal {
                name: string_view::of(c"parseInt"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Number,
                min_args: 1,
                max_args: 2,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(43) = BuiltinGlobal {
                name: string_view::of(c"parseFloat"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Number,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(44) = BuiltinGlobal {
                name: string_view::of(c"isNaN"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(45) = BuiltinGlobal {
                name: string_view::of(c"isFinite"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Boolean,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(46) = BuiltinGlobal {
                name: string_view::of(c"encodeURIComponent"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(47) = BuiltinGlobal {
                name: string_view::of(c"decodeURIComponent"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(48) = BuiltinGlobal {
                name: string_view::of(c"escape"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::String,
                min_args: 1,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            *a.add(49) = BuiltinGlobal {
                name: string_view::of(c"gc"),
                type_: JsType::Function,
                constructible: false,
                instance_type: JsType::Nullish,
                min_args: 0,
                max_args: 1,
                static_methods: vector::<BuiltinFunction, allocator<BuiltinFunction>>::new(),
                static_properties: vector::<string_view, allocator<string_view>>::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::assign_initializer_list_initializer_list_2(
                &raw mut (*this).globals,
                initializer_list::<BuiltinGlobal>::of(t_28.live()),
            );
        }
        // --- natives (all safe with --fuzzing)
        // --------------------------------------
        // Special values and GC natives of Fuzzilli's V8 profile. The
        // NativeCall generator gives several of them a fixed argument shape
        // (generators/values_generators.cc).
        vector::<NativeFunction, allocator<NativeFunction>>::assign_initializer_list_native_function(
            &raw mut (*this).natives,
            initializer_list::of(&[
                NativeFunction {
                    name: string_view::of(c"PrepareFunctionForOptimization"),
                    args: 1,
                    arg_type: JsType::Function,
                },
                NativeFunction {
                    name: string_view::of(c"OptimizeFunctionOnNextCall"),
                    args: 1,
                    arg_type: JsType::Function,
                },
                NativeFunction {
                    name: string_view::of(c"OptimizeMaglevOnNextCall"),
                    args: 1,
                    arg_type: JsType::Function,
                },
                NativeFunction { name: string_view::of(c"CompileBaseline"), args: 1, arg_type: JsType::Function },
                NativeFunction { name: string_view::of(c"DeoptimizeFunction"), args: 1, arg_type: JsType::Function },
                NativeFunction { name: string_view::of(c"DeoptimizeNow"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"NeverOptimizeFunction"), args: 1, arg_type: JsType::Function },
                NativeFunction { name: string_view::of(c"OptimizeOsr"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"BaselineOsr"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"SimulateNewspaceFull"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"ArrayBufferDetach"), args: 1, arg_type: JsType::ArrayBuffer },
                NativeFunction { name: string_view::of(c"HaveSameMap"), args: 2, arg_type: JsType::Object },
                NativeFunction { name: string_view::of(c"HasFastProperties"), args: 1, arg_type: JsType::Object },
                NativeFunction { name: string_view::of(c"HasSmiElements"), args: 1, arg_type: JsType::Array },
                NativeFunction { name: string_view::of(c"HasDoubleElements"), args: 1, arg_type: JsType::Array },
                NativeFunction { name: string_view::of(c"HasHoleyElements"), args: 1, arg_type: JsType::Array },
                NativeFunction { name: string_view::of(c"HasDictionaryElements"), args: 1, arg_type: JsType::Array },
                NativeFunction { name: string_view::of(c"NormalizeElements"), args: 1, arg_type: JsType::Array },
                NativeFunction { name: string_view::of(c"ToFastProperties"), args: 1, arg_type: JsType::Object },
                NativeFunction { name: string_view::of(c"InternalizeString"), args: 1, arg_type: JsType::String },
                NativeFunction { name: string_view::of(c"ConstructConsString"), args: 2, arg_type: JsType::String },
                NativeFunction { name: string_view::of(c"ConstructSlicedString"), args: 2, arg_type: JsType::String },
                NativeFunction { name: string_view::of(c"FlattenString"), args: 1, arg_type: JsType::String },
                NativeFunction { name: string_view::of(c"IsBeingInterpreted"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"SetAllocationTimeout"), args: 2, arg_type: JsType::Number },
                NativeFunction { name: string_view::of(c"WasmStruct"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"WasmArray"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"GetHoleNaN"), args: 0, arg_type: JsType::Unknown },
                NativeFunction { name: string_view::of(c"GetUndefinedNaN"), args: 0, arg_type: JsType::Unknown },
                NativeFunction {
                    name: string_view::of(c"AllocateHeapNumberWithValue"),
                    args: 1,
                    arg_type: JsType::Number,
                },
                NativeFunction { name: string_view::of(c"ConstructThinString"), args: 1, arg_type: JsType::String },
                NativeFunction {
                    name: string_view::of(c"ConstructInternalizedString"),
                    args: 1,
                    arg_type: JsType::String,
                },
                NativeFunction {
                    name: string_view::of(c"MajorGCForCompilerTesting"),
                    args: 0,
                    arg_type: JsType::Unknown,
                },
                NativeFunction {
                    name: string_view::of(c"SetDispatchTableGCInterval"),
                    args: 1,
                    arg_type: JsType::Number,
                },
                NativeFunction { name: string_view::of(c"VerifyType"), args: 1, arg_type: JsType::Unknown },
            ]),
        );
        vector::<string_view, allocator<string_view>>::assign_initializer_list(
            &raw mut (*this).property_names,
            initializer_list::of(&[
                string_view::of(c"a"),
                string_view::of(c"b"),
                string_view::of(c"c"),
                string_view::of(c"d"),
                string_view::of(c"x"),
                string_view::of(c"y"),
                string_view::of(c"z"),
                string_view::of(c"foo"),
                string_view::of(c"bar"),
                string_view::of(c"baz"),
                string_view::of(c"length"),
                string_view::of(c"name"),
                string_view::of(c"value"),
                string_view::of(c"valueOf"),
                string_view::of(c"toString"),
                string_view::of(c"constructor"),
                string_view::of(c"prototype"),
                string_view::of(c"__proto__"),
                string_view::of(c"get"),
                string_view::of(c"set"),
                string_view::of(c"then"),
                string_view::of(c"next"),
                string_view::of(c"done"),
                string_view::of(c"0"),
                string_view::of(c"1"),
                string_view::of(c"2"),
                string_view::of(c"100"),
                string_view::of(c"4294967295"),
                string_view::of(c"-1"),
                string_view::of(c"1.5"),
                string_view::of(c"key"),
                string_view::of(c"size"),
                string_view::of(c"callee"),
                string_view::of(c"caller"),
                string_view::of(c"arguments"),
                string_view::of(c"Symbol.iterator"),
                string_view::of(c"Symbol.toPrimitive"),
                string_view::of(c"Symbol.hasInstance"),
                string_view::of(c"Symbol.species"),
            ]),
        );
        vector::<f64, allocator<f64>>::assign_initializer_list(
            &raw mut (*this).numbers,
            initializer_list::<f64>::of(&[
                0.0,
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
            ]),
        );
        vector::<string_view, allocator<string_view>>::assign_initializer_list(
            &raw mut (*this).strings,
            initializer_list::of(&[
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                string_view::of(c"a"),
                string_view::of(c"ab"),
                string_view::of(c"abc"),
                string_view::of(c"foo"),
                string_view::of(c"bar"),
                string_view::of(c"0"),
                string_view::of(c"1"),
                string_view::of(c"-1"),
                string_view::of(c"1.5"),
                string_view::of(c"NaN"),
                string_view::of(c"undefined"),
                string_view::of(c"null"),
                string_view::of(c"true"),
                string_view::of(c"length"),
                string_view::of(c"constructor"),
                string_view::of(c"__proto__"),
                string_view::of(c"valueOf"),
                string_view::of(c"toString"),
                string_view::of(c"prototype"),
                string_view::of(c"hello world"),
                string_view::of(c"éèà"),
                string_view::of(c"€"),
                string_view::of(c"😀"),
                string_view::of(c"\\u0000"),
                string_view::of(c" "),
                string_view::of(c"\t\n"),
                string_view::of(c"x"),
                string_view::of(c"\x7f"),
                string_view::of(c"\\n"),
            ]),
        );
        VectorStringViewStringView::assign_initializer_list_string_view(
            &raw mut (*this).regexps,
            initializer_list::of(&[
                pair::<string_view, string_view>::with_u1_i8_array_i8::<2, 1>(
                    rt::literal(b"a\0"),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<7, 2>(
                    rt::literal(b"(a|b)*\0"),
                    rt::literal(b"g\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<4, 2>(
                    rt::literal(b"\\d+\0"),
                    rt::literal(b"u\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<3, 2>(
                    rt::literal(b"^$\0"),
                    rt::literal(b"m\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<7, 3>(
                    rt::literal(b"[a-z]+\0"),
                    rt::literal(b"gi\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<13, 1>(
                    rt::literal(b"(?<x>a)\\k<x>\0"),
                    rt::EMPTY.as_ptr() as *const [i8; 1],
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<2, 2>(rt::literal(b".\0"), rt::literal(b"s\0")),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<4, 2>(
                    rt::literal(b"a*?\0"),
                    rt::literal(b"y\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<6, 2>(
                    rt::literal(b"\\p{L}\0"),
                    rt::literal(b"v\0"),
                ),
                pair::<string_view, string_view>::with_u1_i8_array_i8::<5, 2>(
                    rt::literal(b"(?:)\0"),
                    rt::literal(b"d\0"),
                ),
            ]),
        );
        Self::add_typed_model(this);
    }

    pub unsafe fn for_type(this: *const Self, type_: JsType) -> *const BuiltinType {
        for t in rt::each(
            vector::<BuiltinType, allocator<BuiltinType>>::begin(&raw const (*this).types).__i,
            vector::<BuiltinType, allocator<BuiltinType>>::end(&raw const (*this).types).__i,
        ) {
            if (*t).type_ == type_ {
                return t;
            }
        }
        std::ptr::null::<BuiltinType>()
    }

    pub unsafe fn global(this: *const Self, name: string_view) -> *const BuiltinGlobal {
        for g in rt::each(
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::begin(&raw const (*this).globals).__i,
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::end(&raw const (*this).globals).__i,
        ) {
            if eq((*g).name, name) {
                return g;
            }
        }
        std::ptr::null::<BuiltinGlobal>()
    }

    /// Globals whose instance_type is `type` and that are constructible.
    pub unsafe fn constructors_of(
        ret: *mut vector<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>,
        this: *const Self,
        type_: JsType,
    ) {
        *ret = vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::new();
        let _result = rt::guard(ret);
        for g in rt::each(
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::begin(&raw const (*this).globals).__i,
            vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::end(&raw const (*this).globals).__i,
        ) {
            if (*g).constructible && (*g).instance_type == type_ {
                vector::<*const BuiltinGlobal, allocator<*const BuiltinGlobal>>::push_back_move(ret, g);
            }
        }
        core::mem::forget(_result);
    }

    /// Number of discovered members (statics + methods + getters), for logs.
    pub unsafe fn discovered_member_count(this: *const Self) -> usize {
        let mut n: usize = 0;
        for api in rt::each(
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::begin(&raw const (*this).discovered).__i,
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::end(&raw const (*this).discovered).__i,
        ) {
            n = n.wrapping_add(
                vector::<DiscoveredMember, allocator<DiscoveredMember>>::size(&raw const (*api).statics)
                    .wrapping_add(vector::<DiscoveredMember, allocator<DiscoveredMember>>::size(
                        &raw const (*api).methods,
                    ))
                    .wrapping_add(vector::<DiscoveredMember, allocator<DiscoveredMember>>::size(
                        &raw const (*api).getters,
                    )),
            );
        }
        n
    }

    pub unsafe fn intern(this: *mut Self, mut text: string_view) -> string_view {
        deque::<string>::emplace_back_string_view(&raw mut (*this).owned_strings, &raw mut text);
        string::to_string_view(deque::<string>::back_mut::<21>(&raw mut (*this).owned_strings))
    }

    /// JavaScript that enumerates the target's globals and prints them as one
    /// JSON line via redline('REDLINE_PRINT', ...).
    pub unsafe fn introspection_script() -> string_view {
        // Printed as one JSON line: [{"p": "Intl.NumberFormat", "k": "C", "a": 0,
        // "s": [["supportedLocalesOf", 1]], "m": [["format", 1], ...], "g":
        // ["<getter name>", ...]}, ...]. Kinds: F function, C constructor, N
        // namespace object. Shell I/O, process control, threads and WebAssembly
        // are left out on purpose. The deny list names globals and members
        // (`d8.terminateNow`). A call of d8.terminateNow() ends the script, and no
        // try/catch can stop it.
        string_view::from_s(INTROSPECTION_SCRIPT_SCRIPT.p() as *const i8)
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
    pub unsafe fn with_discovered(json: *const string, error: *mut string) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()) as *mut Self;
        Self::construct(p);
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, env = unique_ptr::<Self, default_delete<Self>>::with_p(p));
        let read_members = {
            let env = &raw const env;
            move |array: *const JsonValue, out: *mut vector<DiscoveredMember, allocator<DiscoveredMember>>| {
                if !JsonValue::is_array(array) {
                    return;
                }
                let range = JsonValue::as_array(array);
                for item in rt::each(
                    vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
                    vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
                ) {
                    if JsonValue::is_string(item) {
                        vector::<DiscoveredMember, allocator<DiscoveredMember>>::push_back_move_4(
                            out,
                            &mut DiscoveredMember {
                                name: Self::intern((*env).arrow(), string::to_string_view(JsonValue::as_string(item))),
                                arity: -1,
                                constructor: false,
                            },
                        );
                    } else if JsonValue::is_array(item)
                        && vector::<JsonValue, allocator<JsonValue>>::size(JsonValue::as_array(item)) == 2
                        && JsonValue::is_string(vector::<JsonValue, allocator<JsonValue>>::index(
                            JsonValue::as_array(item),
                            0,
                        ))
                    {
                        let arity = vector::<JsonValue, allocator<JsonValue>>::index(JsonValue::as_array(item), 1);
                        vector::<DiscoveredMember, allocator<DiscoveredMember>>::push_back_move_4(
                            out,
                            &mut DiscoveredMember {
                                name: Self::intern(
                                    (*env).arrow(),
                                    string::to_string_view(JsonValue::as_string(vector::<
                                        JsonValue,
                                        allocator<JsonValue>,
                                    >::index(
                                        JsonValue::as_array(item), 0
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
        };
        rt::scoped!(JsonValue, root = JsonValue::new());
        // The target may have printed other things first; take the last line
        // that looks like a JSON array.
        let start = string::rfind_str(json, c"\n[".as_ptr(), usize::MAX);
        let mut text = rt::room!(string);
        if start == usize::MAX {
            text = string::new_copy(json);
        } else {
            string::substr(&raw mut text, json, start + 1, usize::MAX);
        }
        let _text = rt::guard(&raw mut text);
        if !JsonValue::parse(string::to_string_view(&raw const text), &raw mut root, error) {
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        if !JsonValue::is_array(&raw const root) {
            string::assign_str_2(error, c"introspection output is not a JSON array".as_ptr());
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        let range = JsonValue::as_array(&raw const root);
        for item in rt::each(
            vector::<JsonValue, allocator<JsonValue>>::begin(range).__i,
            vector::<JsonValue, allocator<JsonValue>>::end(range).__i,
        ) {
            if !JsonValue::is_object(item) {
                continue;
            }
            rt::scoped!(DiscoveredApi, api = DiscoveredApi::new());
            {
                rt::temp!(t, string);
                api.path = Self::intern(
                    env.arrow(),
                    string::to_string_view({
                        JsonValue::get_string(
                            t.p(),
                            item,
                            string_view::of(c"p"),
                            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
                        );
                        t.live()
                    }),
                );
            }
            if api.path.empty() {
                continue;
            }
            rt::object!(string, kind = JsonValue::get_string(item, string_view::of(c"k"), string_view::of(c"N")));
            api.kind = if eq_str(kind, c"C".as_ptr()) {
                DiscoveredApiKind::Constructor
            } else if eq_str(kind, c"F".as_ptr()) {
                DiscoveredApiKind::Function
            } else {
                DiscoveredApiKind::Namespace
            };
            api.arity = JsonValue::get_int(item, string_view::of(c"a"), 0) as i32;
            if api.arity < 0 || api.arity > 8 {
                api.arity = 1;
            }
            read_members(JsonValue::get(item, string_view::of(c"s")), &raw mut api.statics);
            read_members(JsonValue::get(item, string_view::of(c"m")), &raw mut api.methods);
            read_members(JsonValue::get(item, string_view::of(c"g")), &raw mut api.getters);
            // Namespaces without anything callable are useless to the generators.
            if matches!(api.kind, DiscoveredApiKind::Namespace)
                && vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const api.statics)
                && vector::<DiscoveredMember, allocator<DiscoveredMember>>::empty(&raw const api.getters)
            {
                continue;
            }
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::push_back_move_6(
                &raw mut (*env.arrow()).discovered,
                &raw mut api,
            );
        }
        if vector::<DiscoveredApi, allocator<DiscoveredApi>>::empty(&raw const (*env.arrow()).discovered) {
            string::assign_str_2(error, c"introspection found no usable globals".as_ptr());
            return unique_ptr::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        // A static that the target also reported as a constructor of its own
        // (Intl.Locale, Temporal.PlainDate) needs `new`.
        let range_2 = &raw mut (*env.arrow()).discovered;
        for api in rt::each(
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::begin_mut(range_2).__i,
            vector::<DiscoveredApi, allocator<DiscoveredApi>>::end_mut(range_2).__i,
        ) {
            for m in rt::each(
                vector::<DiscoveredMember, allocator<DiscoveredMember>>::begin_mut(&raw mut (*api).statics).__i,
                vector::<DiscoveredMember, allocator<DiscoveredMember>>::end_mut(&raw mut (*api).statics).__i,
            ) {
                let mut path = rt::room!(string);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    add_str_string(
                        t_2.p(),
                        {
                            *t.p() = string::with_t((*api).path, rt::zeroed!(allocator<i8>));
                            t.live()
                        },
                        c".".as_ptr(),
                    );
                    add(&raw mut path, t_2.live(), {
                        *t_3.p() = string::with_t((*m).name, rt::zeroed!(allocator<i8>));
                        t_3.live()
                    });
                }
                let _path = rt::guard(&raw mut path);
                let range_3 = &raw mut (*env.arrow()).discovered;
                for other in rt::each(
                    vector::<DiscoveredApi, allocator<DiscoveredApi>>::begin_mut(range_3).__i,
                    vector::<DiscoveredApi, allocator<DiscoveredApi>>::end_mut(range_3).__i,
                ) {
                    if matches!((*other).kind, DiscoveredApiKind::Constructor)
                        && eq((*other).path, string::to_string_view(&raw const path))
                    {
                        (*m).constructor = true;
                        break;
                    }
                }
            }
        }
        unique_ptr::new_move(&raw mut env)
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment.cc, experimental/redline/core/environment.h

use std::marker::PhantomData;
use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::core_::builder::{JsType, js_type};
use crate::include::v8_maybe::NewWithZone;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::span::span;
use crate::lib::string::{add_string, add_string_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorStringViewStringView, vector};
use rt::{Place as _, Ptr, Text as _};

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
            type_: js_type::UNKNOWN,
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
pub unsafe fn int() -> ArgSpec { make(ArgKind::Integer, js_type::NUMBER) }

#[inline]
pub unsafe fn index() -> ArgSpec { make(ArgKind::Index, js_type::NUMBER) }

#[inline]
pub unsafe fn length() -> ArgSpec { make(ArgKind::Length, js_type::NUMBER) }

#[inline]
pub unsafe fn range(min: i32, max: i32) -> ArgSpec {
    let mut a = make(ArgKind::Range, js_type::NUMBER);
    a.min = min;
    a.max = max;
    a
}

#[inline]
pub unsafe fn iterable(element: JsType) -> ArgSpec { make(ArgKind::Iterable, element) }

#[inline]
pub unsafe fn callback(arity: i32) -> ArgSpec {
    let mut a = make(ArgKind::Callback, js_type::FUNCTION);
    a.min = arity;
    a
}

#[inline]
pub unsafe fn options(bag: string_view) -> ArgSpec {
    let mut a = make(ArgKind::Options, js_type::OBJECT);
    a.name = bag;
    a
}

#[inline]
pub unsafe fn enum_(list: string_view) -> ArgSpec {
    let mut a = make(ArgKind::Enum, js_type::STRING);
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
    pub params: span<ArgSpec>,
}

impl BuiltinFunction {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: string_view::new(),
            min_args: 0,
            max_args: 0,
            result: js_type::UNKNOWN,
            args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
            params: span::new(),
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            methods: vector::new_move(other.methods.p()),
            properties: vector::new_move(other.properties.p()),
            writable: vector::new_move(other.writable.p()),
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            type_: other.type_,
            methods: vector::new_copy(other.methods.p()),
            properties: vector::new_copy(other.properties.p()),
            writable: vector::new_copy(other.writable.p()),
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().type_ = other.type_;
        self.methods.assign_value(other.methods.p());
        self.properties.assign_value(other.properties.p());
        self.writable.assign_value(other.writable.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.writable.destroy();
        self.properties.destroy();
        self.methods.destroy();
    }
}

rt::forward!(BuiltinType as NewWithZone<Ptr<BuiltinType>, false, (), (), (), false>: new(other: Ptr<BuiltinType>) -> Self = Self::new_copy);

impl rt::Destroy for BuiltinType {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinType) { BuiltinType::destroy(&*this) }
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
    pub params: span<ArgSpec>,
}

impl BuiltinGlobal {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            name: other.name,
            type_: other.type_,
            constructible: other.constructible,
            instance_type: other.instance_type,
            min_args: other.min_args,
            max_args: other.max_args,
            static_methods: vector::new_move(other.static_methods.p()),
            static_properties: vector::new_move(other.static_properties.p()),
            params: other.params,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            name: other.name,
            type_: other.type_,
            constructible: other.constructible,
            instance_type: other.instance_type,
            min_args: other.min_args,
            max_args: other.max_args,
            static_methods: vector::new_copy(other.static_methods.p()),
            static_properties: vector::new_copy(other.static_properties.p()),
            params: other.params,
        }
    }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().name = other.name;
        self.m().type_ = other.type_;
        self.m().constructible = other.constructible;
        self.m().instance_type = other.instance_type;
        self.m().min_args = other.min_args;
        self.m().max_args = other.max_args;
        self.static_methods.assign_value(other.static_methods.p());
        self.static_properties.assign_value(other.static_properties.p());
        self.m().params = other.params;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.static_properties.destroy();
        self.static_methods.destroy();
    }
}

rt::forward!(BuiltinGlobal as NewWithZone<Ptr<BuiltinGlobal>, false, (), (), (), false>: new(other: Ptr<BuiltinGlobal>) -> Self = Self::new_copy);

impl rt::Destroy for BuiltinGlobal {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuiltinGlobal) { BuiltinGlobal::destroy(&*this) }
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: other.name, values: vector::new_move(other.values.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.values.destroy(); }
}

rt::forward!(EnumList as NewWithZone<Ptr<EnumList>, false, (), (), (), false>: new(other: Ptr<EnumList>) -> Self = Self::new_move);

impl rt::Destroy for EnumList {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumList) { EnumList::destroy(&*this) }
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
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { name: other.name, keys: vector::new_move(other.keys.p()), min_keys: other.min_keys }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.keys.destroy(); }
}

rt::forward!(OptionsBag as NewWithZone<Ptr<OptionsBag>, false, (), (), (), false>: new(other: Ptr<OptionsBag>) -> Self = Self::new_move);

impl rt::Destroy for OptionsBag {
    #[inline(always)]
    unsafe fn destroy(this: *mut OptionsBag) { OptionsBag::destroy(&*this) }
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
            statics: vector::new(),
            methods: vector::new(),
            getters: vector::new(),
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self {
            path: other.path,
            kind: other.kind,
            arity: other.arity,
            statics: vector::new_move(other.statics.p()),
            methods: vector::new_move(other.methods.p()),
            getters: vector::new_move(other.getters.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.getters.destroy();
        self.methods.destroy();
        self.statics.destroy();
    }
}

rt::forward!(DiscoveredApi as NewWithZone<Ptr<DiscoveredApi>, false, (), (), (), false>: new(other: Ptr<DiscoveredApi>) -> Self = Self::new_move);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DiscoveredApiKind {
    Function,
    Constructor,
    Namespace,
}

impl rt::Destroy for DiscoveredApi {
    #[inline(always)]
    unsafe fn destroy(this: *mut DiscoveredApi) { DiscoveredApi::destroy(&*this) }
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
    pub unsafe fn destroy(&self) {
        self.discovered_signatures.destroy();
        self.options.destroy_2();
        self.enums.destroy_2();
        self.owned_params.destroy_2::<21, 21>();
        self.owned_strings.destroy_2::<21, 21>();
        self.discovered.destroy_2();
        self.regexps.destroy();
        self.strings.destroy();
        self.numbers.destroy();
        self.property_names.destroy();
        self.natives.destroy();
        self.types.destroy_2();
        self.globals.destroy_2();
    }
}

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
    pub unsafe fn globals(&self) -> Ptr<vector<BuiltinGlobal, allocator<BuiltinGlobal>>> { self.globals.p() }

    #[inline]
    pub unsafe fn natives(&self) -> Ptr<vector<NativeFunction, allocator<NativeFunction>>> { self.natives.p() }

    #[inline]
    pub unsafe fn discovered(&self) -> Ptr<vector<DiscoveredApi, allocator<DiscoveredApi>>> { self.discovered.p() }

    /// Common property names for synthesized objects/accesses.
    #[inline]
    pub unsafe fn property_names(&self) -> Ptr<vector<string_view, allocator<string_view>>> { self.property_names.p() }

    /// Interesting numbers, strings and regexps.
    #[inline]
    pub unsafe fn numbers(&self) -> Ptr<vector<f64, allocator<f64>>> { self.numbers.p() }

    #[inline]
    pub unsafe fn strings(&self) -> Ptr<vector<string_view, allocator<string_view>>> { self.strings.p() }

    #[inline]
    pub unsafe fn regexps(&self) -> Ptr<VectorStringViewStringView> { self.regexps.p() }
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
        args: [js_type::UNKNOWN, js_type::UNKNOWN, js_type::UNKNOWN],
        params: span::new(),
    };
    f.args[0] = a0;
    f.args[1] = a1;
    f.args[2] = a2;
    f
}

impl Environment {
    pub unsafe fn default() -> Ptr<Self> {
        if DEFAULT_INSTANCE_GUARD.begin() {
            let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
            p.construct();
            *DEFAULT_INSTANCE.p().m() = p;
            DEFAULT_INSTANCE_GUARD.end();
        }
        *DEFAULT_INSTANCE.p()
    }
}

pub static DEFAULT_INSTANCE: rt::Global<Ptr<Environment>> = rt::Global::zeroed();

pub static DEFAULT_INSTANCE_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl Environment {
    /// NOLINT(readability/fn_size)
    pub unsafe fn construct(&self) {
        self.m().globals = vector::<BuiltinGlobal, allocator<BuiltinGlobal>>::new();
        self.m().types = vector::<BuiltinType, allocator<BuiltinType>>::new();
        self.m().natives = vector::<NativeFunction, allocator<NativeFunction>>::new();
        self.m().property_names = vector::<string_view, allocator<string_view>>::new();
        self.m().numbers = vector::<f64, allocator<f64>>::new();
        self.m().strings = vector::<string_view, allocator<string_view>>::new();
        self.m().regexps = VectorStringViewStringView::new();
        self.m().discovered = vector::<DiscoveredApi, allocator<DiscoveredApi>>::new();
        self.m().owned_strings = deque::<string>::new();
        self.m().owned_params = deque::<vector<ArgSpec, allocator<ArgSpec>>>::new();
        self.m().enums = vector::<EnumList, allocator<EnumList>>::new();
        self.m().options = vector::<OptionsBag, allocator<OptionsBag>>::new();
        self.m().discovered_signatures = vector::<DiscoveredSignatureEntry, allocator<DiscoveredSignatureEntry>>::new();
        // --- values by type -------------------------------------------------------
        // No resize() and grow(): they throw for the buffers that are not
        // resizable. The ResizableBuffer generator calls them on buffers
        // that are.
        {
            let mut t = rt::room!([BuiltinFunction; 35]);
            let mut t_2 = rt::room!([string_view; 4]);
            let mut t_3 = rt::room!([BuiltinFunction; 29]);
            let mut t_4 = rt::room!([string_view; 3]);
            let mut t_5 = rt::room!([BuiltinFunction; 5]);
            let mut t_6 = rt::room!([BuiltinFunction; 2]);
            let mut t_7 = rt::room!([BuiltinFunction; 5]);
            let mut t_8 = rt::room!([string_view; 13]);
            let mut t_9 = rt::room!([BuiltinFunction; 4]);
            let mut t_10 = rt::room!([string_view; 3]);
            let mut t_11 = rt::room!([BuiltinFunction; 1]);
            let mut t_12 = rt::room!([string_view; 3]);
            let mut t_13 = rt::room!([BuiltinFunction; 3]);
            let mut t_14 = rt::room!([string_view; 5]);
            let mut t_15 = rt::room!([BuiltinFunction; 9]);
            let mut t_16 = rt::room!([string_view; 1]);
            let mut t_17 = rt::room!([BuiltinFunction; 8]);
            let mut t_18 = rt::room!([string_view; 1]);
            let mut t_19 = rt::room!([BuiltinFunction; 3]);
            let mut t_20 = rt::room!([BuiltinFunction; 11]);
            let mut t_21 = rt::room!([string_view; 6]);
            let mut t_22 = rt::room!([BuiltinFunction; 2]);
            let mut t_23 = rt::room!([string_view; 5]);
            let mut t_24 = rt::room!([BuiltinFunction; 5]);
            let mut t_25 = rt::room!([BuiltinFunction; 1]);
            let mut t_26 = rt::room!([string_view; 3]);
            let mut t_27 = rt::room!([BuiltinFunction; 1]);
            let mut t_28 = rt::room!([string_view; 1]);
            rt::temp!(t_29, [BuiltinType; 16]);
            self.types.assign_initializer_list_initializer_list_2(initializer_list::<BuiltinType>::of(
                ({
                    let a = t_29.p().cast::<BuiltinType>();
                    t = [
                        f(
                            string_view::of(c"push"),
                            0,
                            3,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"pop"),
                            0,
                            0,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"shift"),
                            0,
                            0,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"unshift"),
                            0,
                            3,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"slice"),
                            0,
                            2,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"splice"),
                            1,
                            3,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"concat"),
                            0,
                            2,
                            js_type::ARRAY,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"join"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"reverse"),
                            0,
                            0,
                            js_type::ARRAY,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"sort"),
                            0,
                            1,
                            js_type::ARRAY,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"indexOf"),
                            1,
                            2,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"includes"),
                            1,
                            2,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"map"),
                            1,
                            2,
                            js_type::ARRAY,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"filter"),
                            1,
                            2,
                            js_type::ARRAY,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"forEach"),
                            1,
                            2,
                            js_type::NULLISH,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"reduce"),
                            1,
                            2,
                            js_type::UNKNOWN,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"some"),
                            1,
                            2,
                            js_type::BOOLEAN,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"every"),
                            1,
                            2,
                            js_type::BOOLEAN,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"find"),
                            1,
                            2,
                            js_type::UNKNOWN,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"findIndex"),
                            1,
                            2,
                            js_type::NUMBER,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"findLast"),
                            1,
                            2,
                            js_type::UNKNOWN,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"findLastIndex"),
                            1,
                            2,
                            js_type::NUMBER,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"fill"),
                            1,
                            3,
                            js_type::ARRAY,
                            js_type::UNKNOWN,
                            js_type::NUMBER,
                            js_type::NUMBER,
                        ),
                        f(
                            string_view::of(c"flat"),
                            0,
                            1,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"flatMap"),
                            1,
                            2,
                            js_type::ARRAY,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"at"),
                            1,
                            1,
                            js_type::UNKNOWN,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"keys"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"values"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"entries"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"copyWithin"),
                            2,
                            3,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"lastIndexOf"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toSorted"),
                            0,
                            1,
                            js_type::ARRAY,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toReversed"),
                            0,
                            0,
                            js_type::ARRAY,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"with"),
                            2,
                            2,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.m() = BuiltinType {
                        type_: js_type::ARRAY,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_2 = [
                                string_view::of(c"length"),
                                string_view::of(c"0"),
                                string_view::of(c"1"),
                                string_view::of(c"constructor"),
                            ];
                            t_2.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_3 = [
                        f(
                            string_view::of(c"charAt"),
                            1,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"charCodeAt"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"codePointAt"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"concat"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"indexOf"),
                            1,
                            2,
                            js_type::NUMBER,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"includes"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"startsWith"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"endsWith"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"slice"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"substring"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"substr"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"split"),
                            0,
                            2,
                            js_type::ARRAY,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"replace"),
                            2,
                            2,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"replaceAll"),
                            2,
                            2,
                            js_type::STRING,
                            js_type::STRING,
                            js_type::STRING,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"repeat"),
                            1,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"padStart"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::STRING,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"padEnd"),
                            1,
                            2,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::STRING,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"trim"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toUpperCase"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toLowerCase"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"at"),
                            1,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"match"),
                            1,
                            1,
                            js_type::UNKNOWN,
                            js_type::REGEXP,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"matchAll"),
                            1,
                            1,
                            js_type::OBJECT,
                            js_type::REGEXP,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"search"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::REGEXP,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"localeCompare"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"normalize"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"valueOf"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"isWellFormed"),
                            0,
                            0,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(1).m() = BuiltinType {
                        type_: js_type::STRING,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_3.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_4 = [string_view::of(c"length"), string_view::of(c"0"), string_view::of(c"constructor")];
                            t_4.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_5 = [
                        f(
                            string_view::of(c"toString"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toFixed"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toPrecision"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toExponential"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"valueOf"),
                            0,
                            0,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(2).m() = BuiltinType {
                        type_: js_type::NUMBER,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_5.p().raw())),
                        properties: vector::new(),
                        writable: vector::new(),
                    };
                    t_6 = [
                        f(
                            string_view::of(c"toString"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"valueOf"),
                            0,
                            0,
                            js_type::BIGINT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(3).m() = BuiltinType {
                        type_: js_type::BIGINT,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_6.p().raw())),
                        properties: vector::new(),
                        writable: vector::new(),
                    };
                    t_7 = [
                        f(
                            string_view::of(c"hasOwnProperty"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"valueOf"),
                            0,
                            0,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"isPrototypeOf"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"propertyIsEnumerable"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(4).m() = BuiltinType {
                        type_: js_type::OBJECT,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_7.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_8 = [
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
                            t_8.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_9 = [
                        f(
                            string_view::of(c"call"),
                            0,
                            3,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"apply"),
                            0,
                            2,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::ARRAY,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"bind"),
                            0,
                            2,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(5).m() = BuiltinType {
                        type_: js_type::FUNCTION,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_9.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_10 =
                                [string_view::of(c"length"), string_view::of(c"name"), string_view::of(c"prototype")];
                            t_10.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_11 = [f(
                        string_view::of(c"toString"),
                        0,
                        0,
                        js_type::STRING,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                    )];
                    *a.add(6).m() = BuiltinType {
                        type_: js_type::CLASS,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_11.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_12 =
                                [string_view::of(c"prototype"), string_view::of(c"name"), string_view::of(c"length")];
                            t_12.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_13 = [
                        f(
                            string_view::of(c"test"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"exec"),
                            1,
                            1,
                            js_type::UNKNOWN,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(7).m() = BuiltinType {
                        type_: js_type::REGEXP,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_13.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_14 = [
                                string_view::of(c"lastIndex"),
                                string_view::of(c"source"),
                                string_view::of(c"flags"),
                                string_view::of(c"global"),
                                string_view::of(c"sticky"),
                            ];
                            t_14.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_15 = [
                        f(
                            string_view::of(c"get"),
                            1,
                            1,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"set"),
                            2,
                            2,
                            js_type::MAP,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"has"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"delete"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"clear"),
                            0,
                            0,
                            js_type::NULLISH,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"keys"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"values"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"entries"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"forEach"),
                            1,
                            2,
                            js_type::NULLISH,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(8).m() = BuiltinType {
                        type_: js_type::MAP,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_15.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_16 = [string_view::of(c"size")];
                            t_16.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_17 = [
                        f(
                            string_view::of(c"add"),
                            1,
                            1,
                            js_type::SET,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"has"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"delete"),
                            1,
                            1,
                            js_type::BOOLEAN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"clear"),
                            0,
                            0,
                            js_type::NULLISH,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"values"),
                            0,
                            0,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"forEach"),
                            1,
                            2,
                            js_type::NULLISH,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"union"),
                            1,
                            1,
                            js_type::SET,
                            js_type::SET,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"intersection"),
                            1,
                            1,
                            js_type::SET,
                            js_type::SET,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(9).m() = BuiltinType {
                        type_: js_type::SET,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_17.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_18 = [string_view::of(c"size")];
                            t_18.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_19 = [
                        f(
                            string_view::of(c"then"),
                            1,
                            2,
                            js_type::PROMISE,
                            js_type::FUNCTION,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"catch"),
                            1,
                            1,
                            js_type::PROMISE,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"finally"),
                            1,
                            1,
                            js_type::PROMISE,
                            js_type::FUNCTION,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(10).m() = BuiltinType {
                        type_: js_type::PROMISE,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_19.p().raw())),
                        properties: vector::new(),
                        writable: vector::new(),
                    };
                    t_20 = [
                        f(
                            string_view::of(c"fill"),
                            1,
                            3,
                            js_type::TYPED_ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::NUMBER,
                        ),
                        f(
                            string_view::of(c"set"),
                            1,
                            2,
                            js_type::NULLISH,
                            js_type::ARRAY,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"subarray"),
                            0,
                            2,
                            js_type::TYPED_ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"slice"),
                            0,
                            2,
                            js_type::TYPED_ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"map"),
                            1,
                            2,
                            js_type::TYPED_ARRAY,
                            js_type::FUNCTION,
                            js_type::OBJECT,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"sort"),
                            0,
                            1,
                            js_type::TYPED_ARRAY,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"indexOf"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"join"),
                            0,
                            1,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"reverse"),
                            0,
                            0,
                            js_type::TYPED_ARRAY,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"at"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"copyWithin"),
                            2,
                            3,
                            js_type::TYPED_ARRAY,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(11).m() = BuiltinType {
                        type_: js_type::TYPED_ARRAY,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_20.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_21 = [
                                string_view::of(c"length"),
                                string_view::of(c"byteLength"),
                                string_view::of(c"byteOffset"),
                                string_view::of(c"buffer"),
                                string_view::of(c"0"),
                                string_view::of(c"1"),
                            ];
                            t_21.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_22 = [
                        f(
                            string_view::of(c"slice"),
                            0,
                            2,
                            js_type::ARRAY_BUFFER,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"transfer"),
                            0,
                            1,
                            js_type::ARRAY_BUFFER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(12).m() = BuiltinType {
                        type_: js_type::ARRAY_BUFFER,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_22.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_23 = [
                                string_view::of(c"byteLength"),
                                string_view::of(c"maxByteLength"),
                                string_view::of(c"resizable"),
                                string_view::of(c"detached"),
                                string_view::of(c"growable"),
                            ];
                            t_23.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_24 = [
                        f(
                            string_view::of(c"getTime"),
                            0,
                            0,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"getFullYear"),
                            0,
                            0,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"toISOString"),
                            0,
                            0,
                            js_type::STRING,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"setTime"),
                            1,
                            1,
                            js_type::NUMBER,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                        f(
                            string_view::of(c"valueOf"),
                            0,
                            0,
                            js_type::NUMBER,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                            js_type::UNKNOWN,
                        ),
                    ];
                    *a.add(13).m() = BuiltinType {
                        type_: js_type::DATE,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_24.p().raw())),
                        properties: vector::new(),
                        writable: vector::new(),
                    };
                    t_25 = [f(
                        string_view::of(c"toString"),
                        0,
                        0,
                        js_type::STRING,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                    )];
                    *a.add(14).m() = BuiltinType {
                        type_: js_type::ERROR,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_25.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_26 = [string_view::of(c"message"), string_view::of(c"name"), string_view::of(c"stack")];
                            t_26.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_27 = [f(
                        string_view::of(c"toString"),
                        0,
                        0,
                        js_type::STRING,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                        js_type::UNKNOWN,
                    )];
                    *a.add(15).m() = BuiltinType {
                        type_: js_type::SYMBOL,
                        methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(t_27.p().raw())),
                        properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_28 = [string_view::of(c"description")];
                            t_28.p().raw()
                        })),
                        writable: vector::new(),
                    };
                    t_29.live()
                })
                .raw(),
            ));
        }
        // A store to a getter of a prototype does nothing (or throws in strict
        // code). These properties are data properties that a store changes.
        for type_ in rt::each(self.types.begin_mut().__i, self.types.end_mut().__i) {
            match type_.type_ {
                js_type::ARRAY => {
                    type_.writable.assign_initializer_list(initializer_list::of(&[
                        string_view::of(c"length"),
                        string_view::of(c"0"),
                        string_view::of(c"1"),
                    ]));
                }
                js_type::REGEXP => {
                    type_.writable.assign_initializer_list(initializer_list::of(&[string_view::of(c"lastIndex")]));
                }
                js_type::TYPED_ARRAY => {
                    type_
                        .writable
                        .assign_initializer_list(initializer_list::of(&[string_view::of(c"0"), string_view::of(c"1")]));
                }
                js_type::FUNCTION => {
                    type_.writable.assign_initializer_list(initializer_list::of(&[string_view::of(c"prototype")]));
                }
                js_type::ERROR => {
                    type_.writable.assign_initializer_list(initializer_list::of(&[
                        string_view::of(c"message"),
                        string_view::of(c"name"),
                    ]));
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
            self.globals.assign_initializer_list_initializer_list_2(initializer_list::<BuiltinGlobal>::of(
                ({
                    let a = t_28.p().cast::<BuiltinGlobal>();
                    *a.m() = BuiltinGlobal {
                        name: string_view::of(c"Object"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t = [
                                f(
                                    string_view::of(c"keys"),
                                    1,
                                    1,
                                    js_type::ARRAY,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"values"),
                                    1,
                                    1,
                                    js_type::ARRAY,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"entries"),
                                    1,
                                    1,
                                    js_type::ARRAY,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"assign"),
                                    1,
                                    3,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"freeze"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"seal"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"preventExtensions"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"isFrozen"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"create"),
                                    1,
                                    2,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"getPrototypeOf"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"setPrototypeOf"),
                                    2,
                                    2,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"defineProperty"),
                                    3,
                                    3,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::OBJECT,
                                ),
                                f(
                                    string_view::of(c"getOwnPropertyNames"),
                                    1,
                                    1,
                                    js_type::ARRAY,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"getOwnPropertyDescriptor"),
                                    2,
                                    2,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"fromEntries"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"groupBy"),
                                    2,
                                    2,
                                    js_type::OBJECT,
                                    js_type::ARRAY,
                                    js_type::FUNCTION,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"is"),
                                    2,
                                    2,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"hasOwn"),
                                    2,
                                    2,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_2 = [string_view::of(c"prototype")];
                            t_2.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(1).m() = BuiltinGlobal {
                        name: string_view::of(c"Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_3 = [
                                f(
                                    string_view::of(c"from"),
                                    1,
                                    2,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::FUNCTION,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"of"),
                                    0,
                                    3,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"isArray"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_3.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_4 = [string_view::of(c"prototype")];
                            t_4.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(2).m() = BuiltinGlobal {
                        name: string_view::of(c"Function"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::FUNCTION,
                        min_args: 0,
                        max_args: 2,
                        static_methods: vector::new(),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_5 = [string_view::of(c"prototype")];
                            t_5.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(3).m() = BuiltinGlobal {
                        name: string_view::of(c"String"),
                        type_: js_type::CLASS,
                        constructible: false,
                        instance_type: js_type::STRING,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_6 = [
                                f(
                                    string_view::of(c"fromCharCode"),
                                    0,
                                    3,
                                    js_type::STRING,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"fromCodePoint"),
                                    0,
                                    2,
                                    js_type::STRING,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"raw"),
                                    1,
                                    1,
                                    js_type::STRING,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_6.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_7 = [string_view::of(c"prototype")];
                            t_7.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(4).m() = BuiltinGlobal {
                        name: string_view::of(c"Number"),
                        type_: js_type::CLASS,
                        constructible: false,
                        instance_type: js_type::NUMBER,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_8 = [
                                f(
                                    string_view::of(c"isInteger"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"isSafeInteger"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"isNaN"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"isFinite"),
                                    1,
                                    1,
                                    js_type::BOOLEAN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"parseFloat"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"parseInt"),
                                    1,
                                    2,
                                    js_type::NUMBER,
                                    js_type::STRING,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_8.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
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
                            t_9.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(5).m() = BuiltinGlobal {
                        name: string_view::of(c"Boolean"),
                        type_: js_type::CLASS,
                        constructible: false,
                        instance_type: js_type::BOOLEAN,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(6).m() = BuiltinGlobal {
                        name: string_view::of(c"Symbol"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::SYMBOL,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_10 = [f(
                                string_view::of(c"for"),
                                1,
                                1,
                                js_type::SYMBOL,
                                js_type::STRING,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                            )];
                            t_10.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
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
                            t_11.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(7).m() = BuiltinGlobal {
                        name: string_view::of(c"BigInt"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::BIGINT,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_12 = [
                                f(
                                    string_view::of(c"asIntN"),
                                    2,
                                    2,
                                    js_type::BIGINT,
                                    js_type::NUMBER,
                                    js_type::BIGINT,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"asUintN"),
                                    2,
                                    2,
                                    js_type::BIGINT,
                                    js_type::NUMBER,
                                    js_type::BIGINT,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_12.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(8).m() = BuiltinGlobal {
                        name: string_view::of(c"Math"),
                        type_: js_type::OBJECT,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_13 = [
                                f(
                                    string_view::of(c"abs"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"floor"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"ceil"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"round"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"trunc"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"sign"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"sqrt"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"cbrt"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"pow"),
                                    2,
                                    2,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"max"),
                                    0,
                                    3,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"min"),
                                    0,
                                    3,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"random"),
                                    0,
                                    0,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"sin"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"cos"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"atan2"),
                                    2,
                                    2,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"log"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"exp"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"imul"),
                                    2,
                                    2,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"clz32"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"fround"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"hypot"),
                                    0,
                                    3,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"f16round"),
                                    1,
                                    1,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_13.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_14 = [
                                string_view::of(c"PI"),
                                string_view::of(c"E"),
                                string_view::of(c"LN2"),
                                string_view::of(c"SQRT2"),
                            ];
                            t_14.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(9).m() = BuiltinGlobal {
                        name: string_view::of(c"JSON"),
                        type_: js_type::OBJECT,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_15 = [
                                f(
                                    string_view::of(c"stringify"),
                                    1,
                                    3,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"parse"),
                                    1,
                                    2,
                                    js_type::UNKNOWN,
                                    js_type::STRING,
                                    js_type::FUNCTION,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"rawJSON"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_15.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(10).m() = BuiltinGlobal {
                        name: string_view::of(c"Reflect"),
                        type_: js_type::OBJECT,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_16 = [
                                f(
                                    string_view::of(c"get"),
                                    2,
                                    3,
                                    js_type::UNKNOWN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"set"),
                                    3,
                                    3,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"has"),
                                    2,
                                    2,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"ownKeys"),
                                    1,
                                    1,
                                    js_type::ARRAY,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"apply"),
                                    3,
                                    3,
                                    js_type::UNKNOWN,
                                    js_type::FUNCTION,
                                    js_type::UNKNOWN,
                                    js_type::ARRAY,
                                ),
                                f(
                                    string_view::of(c"construct"),
                                    2,
                                    3,
                                    js_type::OBJECT,
                                    js_type::CLASS,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"defineProperty"),
                                    3,
                                    3,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::OBJECT,
                                ),
                                f(
                                    string_view::of(c"deleteProperty"),
                                    2,
                                    2,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::STRING,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"getPrototypeOf"),
                                    1,
                                    1,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"setPrototypeOf"),
                                    2,
                                    2,
                                    js_type::BOOLEAN,
                                    js_type::OBJECT,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_16.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(11).m() = BuiltinGlobal {
                        name: string_view::of(c"Map"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::MAP,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_17 = [f(
                                string_view::of(c"groupBy"),
                                2,
                                2,
                                js_type::MAP,
                                js_type::ARRAY,
                                js_type::FUNCTION,
                                js_type::UNKNOWN,
                            )];
                            t_17.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(12).m() = BuiltinGlobal {
                        name: string_view::of(c"Set"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::SET,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(13).m() = BuiltinGlobal {
                        name: string_view::of(c"WeakMap"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::WEAK_MAP,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(14).m() = BuiltinGlobal {
                        name: string_view::of(c"WeakSet"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::WEAK_SET,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(15).m() = BuiltinGlobal {
                        name: string_view::of(c"WeakRef"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::WEAK_REF,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(16).m() = BuiltinGlobal {
                        name: string_view::of(c"FinalizationRegistry"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::FINALIZATION_REGISTRY,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(17).m() = BuiltinGlobal {
                        name: string_view::of(c"Promise"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::PROMISE,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_18 = [
                                f(
                                    string_view::of(c"resolve"),
                                    0,
                                    1,
                                    js_type::PROMISE,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"reject"),
                                    0,
                                    1,
                                    js_type::PROMISE,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"all"),
                                    1,
                                    1,
                                    js_type::PROMISE,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"allSettled"),
                                    1,
                                    1,
                                    js_type::PROMISE,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"race"),
                                    1,
                                    1,
                                    js_type::PROMISE,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"any"),
                                    1,
                                    1,
                                    js_type::PROMISE,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"withResolvers"),
                                    0,
                                    0,
                                    js_type::OBJECT,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"try"),
                                    1,
                                    2,
                                    js_type::PROMISE,
                                    js_type::FUNCTION,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                            ];
                            t_18.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(18).m() = BuiltinGlobal {
                        name: string_view::of(c"RegExp"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::REGEXP,
                        min_args: 1,
                        max_args: 2,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(19).m() = BuiltinGlobal {
                        name: string_view::of(c"Date"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::DATE,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_19 = [f(
                                string_view::of(c"now"),
                                0,
                                0,
                                js_type::NUMBER,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                            )];
                            t_19.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(20).m() = BuiltinGlobal {
                        name: string_view::of(c"Error"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::ERROR,
                        min_args: 0,
                        max_args: 2,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_20 = [f(
                                string_view::of(c"captureStackTrace"),
                                1,
                                1,
                                js_type::NULLISH,
                                js_type::OBJECT,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                            )];
                            t_20.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(21).m() = BuiltinGlobal {
                        name: string_view::of(c"TypeError"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::ERROR,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(22).m() = BuiltinGlobal {
                        name: string_view::of(c"RangeError"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::ERROR,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(23).m() = BuiltinGlobal {
                        name: string_view::of(c"ArrayBuffer"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::ARRAY_BUFFER,
                        min_args: 1,
                        max_args: 2,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_21 = [f(
                                string_view::of(c"isView"),
                                1,
                                1,
                                js_type::BOOLEAN,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                            )];
                            t_21.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(24).m() = BuiltinGlobal {
                        name: string_view::of(c"SharedArrayBuffer"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::SHARED_ARRAY_BUFFER,
                        min_args: 1,
                        max_args: 2,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(25).m() = BuiltinGlobal {
                        name: string_view::of(c"DataView"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::DATA_VIEW,
                        min_args: 1,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(26).m() = BuiltinGlobal {
                        name: string_view::of(c"Uint8Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_22 = [
                                f(
                                    string_view::of(c"from"),
                                    1,
                                    1,
                                    js_type::TYPED_ARRAY,
                                    js_type::ARRAY,
                                    js_type::UNKNOWN,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"of"),
                                    0,
                                    3,
                                    js_type::TYPED_ARRAY,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                            ];
                            t_22.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_23 = [string_view::of(c"BYTES_PER_ELEMENT")];
                            t_23.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(27).m() = BuiltinGlobal {
                        name: string_view::of(c"Int8Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(28).m() = BuiltinGlobal {
                        name: string_view::of(c"Uint8ClampedArray"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(29).m() = BuiltinGlobal {
                        name: string_view::of(c"Int16Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(30).m() = BuiltinGlobal {
                        name: string_view::of(c"Uint16Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(31).m() = BuiltinGlobal {
                        name: string_view::of(c"Int32Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(32).m() = BuiltinGlobal {
                        name: string_view::of(c"Uint32Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(33).m() = BuiltinGlobal {
                        name: string_view::of(c"Float32Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(34).m() = BuiltinGlobal {
                        name: string_view::of(c"Float64Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(35).m() = BuiltinGlobal {
                        name: string_view::of(c"BigInt64Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(36).m() = BuiltinGlobal {
                        name: string_view::of(c"BigUint64Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(37).m() = BuiltinGlobal {
                        name: string_view::of(c"Float16Array"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::TYPED_ARRAY,
                        min_args: 0,
                        max_args: 3,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(38).m() = BuiltinGlobal {
                        name: string_view::of(c"Proxy"),
                        type_: js_type::CLASS,
                        constructible: true,
                        instance_type: js_type::OBJECT,
                        min_args: 2,
                        max_args: 2,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_24 = [f(
                                string_view::of(c"revocable"),
                                2,
                                2,
                                js_type::OBJECT,
                                js_type::OBJECT,
                                js_type::OBJECT,
                                js_type::UNKNOWN,
                            )];
                            t_24.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(39).m() = BuiltinGlobal {
                        name: string_view::of(c"Atomics"),
                        type_: js_type::OBJECT,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_25 = [
                                f(
                                    string_view::of(c"add"),
                                    3,
                                    3,
                                    js_type::NUMBER,
                                    js_type::TYPED_ARRAY,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"load"),
                                    2,
                                    2,
                                    js_type::NUMBER,
                                    js_type::TYPED_ARRAY,
                                    js_type::NUMBER,
                                    js_type::UNKNOWN,
                                ),
                                f(
                                    string_view::of(c"store"),
                                    3,
                                    3,
                                    js_type::NUMBER,
                                    js_type::TYPED_ARRAY,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                                f(
                                    string_view::of(c"compareExchange"),
                                    4,
                                    4,
                                    js_type::NUMBER,
                                    js_type::TYPED_ARRAY,
                                    js_type::NUMBER,
                                    js_type::NUMBER,
                                ),
                            ];
                            t_25.p().raw()
                        })),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(40).m() = BuiltinGlobal {
                        name: string_view::of(c"Iterator"),
                        type_: js_type::CLASS,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of({
                            t_26 = [f(
                                string_view::of(c"from"),
                                1,
                                1,
                                js_type::OBJECT,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                                js_type::UNKNOWN,
                            )];
                            t_26.p().raw()
                        })),
                        static_properties: vector::from_initializer_list(initializer_list::<string_view>::of({
                            t_27 = [string_view::of(c"prototype")];
                            t_27.p().raw()
                        })),
                        params: span::new(),
                    };
                    *a.add(41).m() = BuiltinGlobal {
                        name: string_view::of(c"globalThis"),
                        type_: js_type::OBJECT,
                        constructible: false,
                        instance_type: js_type::OBJECT,
                        min_args: 0,
                        max_args: 0,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(42).m() = BuiltinGlobal {
                        name: string_view::of(c"parseInt"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::NUMBER,
                        min_args: 1,
                        max_args: 2,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(43).m() = BuiltinGlobal {
                        name: string_view::of(c"parseFloat"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::NUMBER,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(44).m() = BuiltinGlobal {
                        name: string_view::of(c"isNaN"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::BOOLEAN,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(45).m() = BuiltinGlobal {
                        name: string_view::of(c"isFinite"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::BOOLEAN,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(46).m() = BuiltinGlobal {
                        name: string_view::of(c"encodeURIComponent"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::STRING,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(47).m() = BuiltinGlobal {
                        name: string_view::of(c"decodeURIComponent"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::STRING,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(48).m() = BuiltinGlobal {
                        name: string_view::of(c"escape"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::STRING,
                        min_args: 1,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    *a.add(49).m() = BuiltinGlobal {
                        name: string_view::of(c"gc"),
                        type_: js_type::FUNCTION,
                        constructible: false,
                        instance_type: js_type::NULLISH,
                        min_args: 0,
                        max_args: 1,
                        static_methods: vector::new(),
                        static_properties: vector::new(),
                        params: span::new(),
                    };
                    t_28.live()
                })
                .raw(),
            ));
        }
        // --- natives (all safe with --fuzzing)
        // --------------------------------------
        // Special values and GC natives of Fuzzilli's V8 profile. The
        // NativeCall generator gives several of them a fixed argument shape
        // (generators/values_generators.cc).
        self.natives.assign_initializer_list_native_function(initializer_list::of(&[
            NativeFunction {
                name: string_view::of(c"PrepareFunctionForOptimization"),
                args: 1,
                arg_type: js_type::FUNCTION,
            },
            NativeFunction {
                name: string_view::of(c"OptimizeFunctionOnNextCall"),
                args: 1,
                arg_type: js_type::FUNCTION,
            },
            NativeFunction { name: string_view::of(c"OptimizeMaglevOnNextCall"), args: 1, arg_type: js_type::FUNCTION },
            NativeFunction { name: string_view::of(c"CompileBaseline"), args: 1, arg_type: js_type::FUNCTION },
            NativeFunction { name: string_view::of(c"DeoptimizeFunction"), args: 1, arg_type: js_type::FUNCTION },
            NativeFunction { name: string_view::of(c"DeoptimizeNow"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"NeverOptimizeFunction"), args: 1, arg_type: js_type::FUNCTION },
            NativeFunction { name: string_view::of(c"OptimizeOsr"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"BaselineOsr"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"SimulateNewspaceFull"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"ArrayBufferDetach"), args: 1, arg_type: js_type::ARRAY_BUFFER },
            NativeFunction { name: string_view::of(c"HaveSameMap"), args: 2, arg_type: js_type::OBJECT },
            NativeFunction { name: string_view::of(c"HasFastProperties"), args: 1, arg_type: js_type::OBJECT },
            NativeFunction { name: string_view::of(c"HasSmiElements"), args: 1, arg_type: js_type::ARRAY },
            NativeFunction { name: string_view::of(c"HasDoubleElements"), args: 1, arg_type: js_type::ARRAY },
            NativeFunction { name: string_view::of(c"HasHoleyElements"), args: 1, arg_type: js_type::ARRAY },
            NativeFunction { name: string_view::of(c"HasDictionaryElements"), args: 1, arg_type: js_type::ARRAY },
            NativeFunction { name: string_view::of(c"NormalizeElements"), args: 1, arg_type: js_type::ARRAY },
            NativeFunction { name: string_view::of(c"ToFastProperties"), args: 1, arg_type: js_type::OBJECT },
            NativeFunction { name: string_view::of(c"InternalizeString"), args: 1, arg_type: js_type::STRING },
            NativeFunction { name: string_view::of(c"ConstructConsString"), args: 2, arg_type: js_type::STRING },
            NativeFunction { name: string_view::of(c"ConstructSlicedString"), args: 2, arg_type: js_type::STRING },
            NativeFunction { name: string_view::of(c"FlattenString"), args: 1, arg_type: js_type::STRING },
            NativeFunction { name: string_view::of(c"IsBeingInterpreted"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"SetAllocationTimeout"), args: 2, arg_type: js_type::NUMBER },
            NativeFunction { name: string_view::of(c"WasmStruct"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"WasmArray"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"GetHoleNaN"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"GetUndefinedNaN"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction {
                name: string_view::of(c"AllocateHeapNumberWithValue"),
                args: 1,
                arg_type: js_type::NUMBER,
            },
            NativeFunction { name: string_view::of(c"ConstructThinString"), args: 1, arg_type: js_type::STRING },
            NativeFunction {
                name: string_view::of(c"ConstructInternalizedString"),
                args: 1,
                arg_type: js_type::STRING,
            },
            NativeFunction { name: string_view::of(c"MajorGCForCompilerTesting"), args: 0, arg_type: js_type::UNKNOWN },
            NativeFunction { name: string_view::of(c"SetDispatchTableGCInterval"), args: 1, arg_type: js_type::NUMBER },
            NativeFunction { name: string_view::of(c"VerifyType"), args: 1, arg_type: js_type::UNKNOWN },
        ]));
        self.property_names.assign_initializer_list(initializer_list::of(&[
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
        ]));
        self.numbers.assign_initializer_list(initializer_list::<f64>::of(&[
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
        ]));
        self.strings.assign_initializer_list(initializer_list::of(&[
            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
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
        ]));
        self.regexps.assign_initializer_list_string_view(initializer_list::of(&[
            pair::<string_view, string_view>::with_u1_i8_i8::<2, 1>(
                Ptr::new(rt::literal(b"a\0")),
                Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<7, 2>(
                Ptr::new(rt::literal(b"(a|b)*\0")),
                Ptr::new(rt::literal(b"g\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<4, 2>(
                Ptr::new(rt::literal(b"\\d+\0")),
                Ptr::new(rt::literal(b"u\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<3, 2>(
                Ptr::new(rt::literal(b"^$\0")),
                Ptr::new(rt::literal(b"m\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<7, 3>(
                Ptr::new(rt::literal(b"[a-z]+\0")),
                Ptr::new(rt::literal(b"gi\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<13, 1>(
                Ptr::new(rt::literal(b"(?<x>a)\\k<x>\0")),
                Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<2, 2>(
                Ptr::new(rt::literal(b".\0")),
                Ptr::new(rt::literal(b"s\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<4, 2>(
                Ptr::new(rt::literal(b"a*?\0")),
                Ptr::new(rt::literal(b"y\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<6, 2>(
                Ptr::new(rt::literal(b"\\p{L}\0")),
                Ptr::new(rt::literal(b"v\0")),
            ),
            pair::<string_view, string_view>::with_u1_i8_i8::<5, 2>(
                Ptr::new(rt::literal(b"(?:)\0")),
                Ptr::new(rt::literal(b"d\0")),
            ),
        ]));
        self.add_typed_model();
    }

    pub unsafe fn for_type(&self, type_: JsType) -> Ptr<BuiltinType> {
        for t in rt::each(self.types.begin().__i, self.types.end().__i) {
            if t.type_ == type_ {
                return t;
            }
        }
        Ptr::null()
    }

    pub unsafe fn global(&self, name: string_view) -> Ptr<BuiltinGlobal> {
        for g in rt::each(self.globals.begin().__i, self.globals.end().__i) {
            if eq(g.name, name) {
                return g;
            }
        }
        Ptr::null()
    }

    /// Globals whose instance_type is `type` and that are constructible.
    pub unsafe fn constructors_of(
        &self,
        ret: Ptr<vector<Ptr<BuiltinGlobal>, allocator<Ptr<BuiltinGlobal>>>>,
        type_: JsType,
    ) {
        *ret.m() = vector::new();
        let _result = rt::guard(ret);
        for g in rt::each(self.globals.begin().__i, self.globals.end().__i) {
            if g.constructible && g.instance_type == type_ {
                ret.push_back_move(g);
            }
        }
        core::mem::forget(_result);
    }

    /// Number of discovered members (statics + methods + getters), for logs.
    pub unsafe fn discovered_member_count(&self) -> usize {
        let mut n: usize = 0;
        for api in rt::each(self.discovered.begin().__i, self.discovered.end().__i) {
            n = n.wrapping_add(api.statics.size().wrapping_add(api.methods.size()).wrapping_add(api.getters.size()));
        }
        n
    }

    pub unsafe fn intern(&self, mut text: string_view) -> string_view {
        self.owned_strings.emplace_back_2::<Ptr<string_view>, _, 21>(text.p());
        self.owned_strings.back_mut::<21>().to_basic_string_view()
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
        string_view::from_value(INTROSPECTION_SCRIPT_SCRIPT.p().cast())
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
    pub unsafe fn with_discovered(json: Ptr<string>, error: Ptr<string>) -> unique_ptr<Self, default_delete<Self>> {
        let p = rt::operator_new(size_of::<Self>()).cast::<Self>();
        p.construct();
        rt::scoped!(unique_ptr<Self, default_delete<Self>>, env = unique_ptr::<Self, default_delete<Self>>::with_ptr(p));
        let read_members = {
            let env = env.p();
            move |array: Ptr<JsonValue>, out: Ptr<vector<DiscoveredMember, allocator<DiscoveredMember>>>| {
                if !array.is_array() {
                    return;
                }
                let range = array.as_array();
                for item in rt::each(range.begin().__i, range.end().__i) {
                    if item.is_string() {
                        out.push_back(Ptr::to(&mut DiscoveredMember {
                            name: env.intern(item.as_string().to_basic_string_view()),
                            arity: -1,
                            constructor: false,
                        }));
                    } else if item.is_array() && item.as_array().size() == 2 && item.as_array().index(0).is_string() {
                        let arity = item.as_array().index(1);
                        out.push_back(Ptr::to(&mut DiscoveredMember {
                            name: env.intern(item.as_array().index(0).as_string().to_basic_string_view()),
                            arity: if arity.is_number() { rt::f64_to_i32(arity.as_number()) } else { 1 },
                            constructor: false,
                        }));
                    }
                }
            }
        };
        rt::scoped!(JsonValue, root = JsonValue::new());
        // The target may have printed other things first; take the last line
        // that looks like a JSON array.
        let start = json.rfind_str(c"\n[".p(), usize::MAX);
        let mut text = rt::room!(string);
        if start == usize::MAX {
            text = string::new_copy(json);
        } else {
            json.substr(text.p(), start.wrapping_add(1), usize::MAX);
        }
        let _text = rt::guard(text.p());
        if !JsonValue::parse(text.to_basic_string_view(), root.p(), error) {
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        if !root.is_array() {
            error.assign_str_2(c"introspection output is not a JSON array".p());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        let range = root.as_array();
        for item in rt::each(range.begin().__i, range.end().__i) {
            if !item.is_object() {
                continue;
            }
            rt::scoped!(DiscoveredApi, api = DiscoveredApi::new());
            {
                rt::temp!(t, string);
                api.path = env.intern(
                    ({
                        item.get_string(
                            t.p(),
                            string_view::of(c"p"),
                            string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
                        );
                        t.live()
                    })
                    .to_basic_string_view(),
                );
            }
            if api.path.empty() {
                continue;
            }
            rt::object!(string, kind = item.get_string(string_view::of(c"k"), string_view::of(c"N")));
            api.kind = if eq_str(kind, c"C".p()) {
                DiscoveredApiKind::Constructor
            } else if eq_str(kind, c"F".p()) {
                DiscoveredApiKind::Function
            } else {
                DiscoveredApiKind::Namespace
            };
            api.arity = item.get_int(string_view::of(c"a"), 0) as i32;
            if api.arity < 0 || api.arity > 8 {
                api.arity = 1;
            }
            read_members(item.get(string_view::of(c"s")), api.statics.p());
            read_members(item.get(string_view::of(c"m")), api.methods.p());
            read_members(item.get(string_view::of(c"g")), api.getters.p());
            // Namespaces without anything callable are useless to the generators.
            if matches!(api.kind, DiscoveredApiKind::Namespace) && api.statics.empty() && api.getters.empty() {
                continue;
            }
            env.discovered.push_back_move_2(api.p());
        }
        if env.discovered.empty() {
            error.assign_str_2(c"introspection found no usable globals".p());
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        // A static that the target also reported as a constructor of its own
        // (Intl.Locale, Temporal.PlainDate) needs `new`.
        let range_2 = env.discovered.p();
        for api in rt::each(range_2.begin_mut().__i, range_2.end_mut().__i) {
            for m in rt::each(api.statics.begin_mut().__i, api.statics.end_mut().__i) {
                let mut path = rt::room!(string);
                {
                    rt::scoped!(string, t = string::with_string_view(api.path, rt::zeroed!(allocator<i8>)));
                    rt::object!(string, t_2 = add_string(t.p(), c".".p()));
                    rt::scoped!(string, t_3 = string::with_string_view(m.name, rt::zeroed!(allocator<i8>)));
                    add_string_string(path.p(), t_2, t_3.p());
                }
                let _path = rt::guard(path.p());
                let range_3 = env.discovered.p();
                for other in rt::each(range_3.begin_mut().__i, range_3.end_mut().__i) {
                    if matches!(other.kind, DiscoveredApiKind::Constructor)
                        && eq(other.path, path.to_basic_string_view())
                    {
                        m.m().constructor = true;
                        break;
                    }
                }
            }
        }
        unique_ptr::new_move(env.p())
    }
}

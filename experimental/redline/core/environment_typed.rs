// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment_typed.cc

use std::marker::PhantomData;
use std::ptr;
use crate::experimental::redline::core_::environment;
use crate::experimental::redline::core_::builder::{JsType, js_type};
use crate::experimental::redline::core_::environment::{
    ArgKind, ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredSignatureEntry, EnumList, Environment,
    OptionKey, OptionsBag, any, callback, enum_, index, int, iterable, length, of, opt, options, rest,
};
use crate::lib::algorithm::find_wrap_iter_3;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::span::span;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::{erase_if_2, vector};

/// The coarse hint of a typed parameter, for the code that reads
/// BuiltinFunction::args.
pub unsafe fn coarse_type(spec_: *const ArgSpec) -> JsType {
    match (*spec_).kind {
        ArgKind::Any => js_type::UNKNOWN,
        ArgKind::Value | ArgKind::Instance => (*spec_).type_,
        ArgKind::Integer | ArgKind::Index | ArgKind::Length | ArgKind::Range => js_type::NUMBER,
        ArgKind::Iterable => js_type::ARRAY,
        ArgKind::Callback => js_type::FUNCTION,
        ArgKind::Options => js_type::OBJECT,
        ArgKind::Enum => js_type::STRING,
    }
}

impl Environment {
    /// Keeps a parameter list alive as long as the environment.
    pub unsafe fn keep_params(
        this: *mut Self,
        params: *mut vector<ArgSpec, allocator<ArgSpec>>,
    ) -> span<ArgSpec, *const ArgSpec> {
        deque::push_back::<21>(&raw mut (*this).owned_params, params);
        span::from_value_vector(deque::back_mut::<21>(&raw mut (*this).owned_params))
    }

    /// The named string lists and options bags of typed parameters (ArgSpec
    /// kinds Enum and kOptions), or nullptr for an unknown name.
    pub unsafe fn enum_(this: *const Self, name: string_view) -> *const EnumList {
        for e in rt::each(vector::begin(&raw const (*this).enums).__i, vector::end(&raw const (*this).enums).__i) {
            if eq((*e).name, name) {
                return e;
            }
        }
        ptr::null()
    }

    pub unsafe fn options(this: *const Self, name: string_view) -> *const OptionsBag {
        for o in rt::each(vector::begin(&raw const (*this).options).__i, vector::end(&raw const (*this).options).__i) {
            if eq((*o).name, name) {
                return o;
            }
        }
        ptr::null()
    }

    /// The signature that the model knows for a discovered callable, or
    /// nullptr. `member` empty: the API itself (`new Path(...)` or
    /// `Path(...)`). Otherwise a static of `path`, or a prototype method if
    /// `prototype` is true. The DiscoveredApi generator uses it instead of the
    /// arity that the target reports.
    pub unsafe fn discovered_signature(
        this: *const Self,
        path: string_view,
        member: string_view,
        prototype: bool,
    ) -> *const BuiltinFunction {
        // Explicit entries, and the typed constructors of the model.
        for e in rt::each(
            vector::begin(&raw const (*this).discovered_signatures).__i,
            vector::end(&raw const (*this).discovered_signatures).__i,
        ) {
            if eq((*e).path, path) && eq((*e).member, member) && (*e).prototype == prototype {
                return &raw const (*e).function;
            }
        }
        let g: *const BuiltinGlobal = if member.empty() { ptr::null() } else { Self::global(this, path) };
        if g.is_null() {
            return ptr::null();
        }
        if !prototype {
            for f in rt::each(
                vector::begin(&raw const (*g).static_methods).__i,
                vector::end(&raw const (*g).static_methods).__i,
            ) {
                if eq((*f).name, member) {
                    return f;
                }
            }
            return ptr::null();
        }
        let bt = Self::for_type(this, (*g).instance_type);
        if !bt.is_null() {
            for f in rt::each(vector::begin(&raw const (*bt).methods).__i, vector::end(&raw const (*bt).methods).__i) {
                if eq((*f).name, member) {
                    return f;
                }
            }
        }
        ptr::null()
    }

    /// Adds the typed part of the model (environment_typed.cc): parameter
    /// lists, enums, options bags and the types that the coarse tables lack.
    /// NOLINT(readability/fn_size)
    pub unsafe fn add_typed_model(this: *mut Self) {
        // --- helpers --------------------------------------------------------------

        // A typed signature. The arity and the coarse hints follow from the
        // parameter list.
        let sig = move |name: string_view,
                        result: JsType,
                        params: *mut vector<ArgSpec, allocator<ArgSpec>>|
              -> BuiltinFunction {
            let mut f = BuiltinFunction::new();
            f.name = name;
            f.result = result;
            let mut optional = false;
            for i in 0..vector::size(params) {
                let p = vector::index_mut(params, i) as *const ArgSpec;
                if i < 3 {
                    *(&raw mut f.args as *mut JsType).add(i) = coarse_type(p);
                }
                optional = optional || (*p).optional;
                if !optional {
                    f.min_args = f.min_args.wrapping_add(1);
                }
                f.max_args = f.max_args.wrapping_add(if (*p).rest { 2 } else { 1 });
            }
            f.params = Self::keep_params(this, &mut rt::scoped(vector::new_move(params)).0);
            f
        };
        let type_of = move |type_: JsType| -> *mut BuiltinType {
            for t in
                rt::each(vector::begin_mut(&raw mut (*this).types).__i, vector::end_mut(&raw mut (*this).types).__i)
            {
                if (*t).type_ == type_ {
                    return t;
                }
            }
            vector::push_back_move_5(
                &raw mut (*this).types,
                &mut rt::scoped(BuiltinType {
                    type_,
                    methods: vector::new(),
                    properties: vector::new(),
                    writable: vector::new(),
                })
                .0,
            );
            vector::back_mut(&raw mut (*this).types)
        };
        // Adds methods to a type, or replaces the ones with the same name.
        let methods = move |type_: JsType,
                            list: *mut vector<BuiltinFunction, allocator<BuiltinFunction>>,
                            properties: *mut vector<string_view, allocator<string_view>>| {
            let mut t: *mut BuiltinType = type_of(type_);
            for f in rt::each(vector::begin_mut(list).__i, vector::end_mut(list).__i) {
                let mut replaced = false;
                for old in
                    rt::each(vector::begin_mut(&raw mut (*t).methods).__i, vector::end_mut(&raw mut (*t).methods).__i)
                {
                    if eq((*old).name, (*f).name) {
                        *old = *f;
                        replaced = true;
                        break;
                    }
                }
                if !replaced {
                    vector::push_back_copy_5(&raw mut (*t).methods, f);
                }
            }
            for p in rt::values(vector::begin_mut(properties).__i, vector::end_mut(properties).__i) {
                if eq_wrap_iter(
                    find_wrap_iter_3(
                        vector::begin_mut(&raw mut (*t).properties),
                        vector::end_mut(&raw mut (*t).properties),
                        &raw const p,
                    ),
                    vector::end_mut(&raw mut (*t).properties),
                ) {
                    vector::push_back_copy(&raw mut (*t).properties, p);
                }
            }
        };
        let global = move |name: string_view| -> *mut BuiltinGlobal {
            for g in
                rt::each(vector::begin_mut(&raw mut (*this).globals).__i, vector::end_mut(&raw mut (*this).globals).__i)
            {
                if eq((*g).name, name) {
                    return g;
                }
            }
            ptr::null_mut::<BuiltinGlobal>()
        };
        // Adds a constructor or a namespace, or completes an existing one: its
        // parameters and its statics (replaced by name). A typed constructor is
        // also the signature of its discovered path.
        let declare = move |g: *mut BuiltinGlobal| {
            if !(*g).params.empty() {
                let mut f = BuiltinFunction::new();
                f.name = (*g).name;
                f.min_args = (*g).min_args;
                f.max_args = (*g).max_args;
                f.result = (*g).instance_type;
                f.params = (*g).params;
                vector::push_back_move_3(
                    &raw mut (*this).discovered_signatures,
                    &mut DiscoveredSignatureEntry {
                        path: (*g).name,
                        member: string_view::new(),
                        prototype: false,
                        function: f,
                    },
                );
            }
            let old: *mut BuiltinGlobal = global((*g).name);
            if old.is_null() {
                vector::push_back_move_5(&raw mut (*this).globals, g);
                return;
            }
            if !(*g).params.empty() {
                (*old).params = (*g).params;
                (*old).min_args = (*g).min_args;
                (*old).max_args = (*g).max_args;
            }
            for f in rt::each(
                vector::begin_mut(&raw mut (*g).static_methods).__i,
                vector::end_mut(&raw mut (*g).static_methods).__i,
            ) {
                let mut replaced = false;
                for m in rt::each(
                    vector::begin_mut(&raw mut (*old).static_methods).__i,
                    vector::end_mut(&raw mut (*old).static_methods).__i,
                ) {
                    if eq((*m).name, (*f).name) {
                        *m = *f;
                        replaced = true;
                        break;
                    }
                }
                if !replaced {
                    vector::push_back_copy_5(&raw mut (*old).static_methods, f);
                }
            }
            for p in rt::values(
                vector::begin_mut(&raw mut (*g).static_properties).__i,
                vector::end_mut(&raw mut (*g).static_properties).__i,
            ) {
                vector::push_back_copy(&raw mut (*old).static_properties, p);
            }
        };
        // A constructible global with a typed constructor.
        let constructor =
            move |ret: *mut BuiltinGlobal,
                  name: string_view,
                  instance: JsType,
                  params: *mut vector<ArgSpec, allocator<ArgSpec>>,
                  statics: *mut vector<BuiltinFunction, allocator<BuiltinFunction>>| {
                let mut f: BuiltinFunction = sig(name, instance, &mut rt::scoped(vector::new_move(params)).0);
                *ret = BuiltinGlobal {
                    name,
                    type_: js_type::CLASS,
                    constructible: true,
                    instance_type: instance,
                    min_args: f.min_args,
                    max_args: f.max_args,
                    static_methods: vector::new_move(statics),
                    static_properties: vector::new(),
                    params: span::<ArgSpec, *const ArgSpec>::new(),
                };
                let _g = rt::guard(ret);
                (*ret).params = f.params;
                core::mem::forget(_g);
            };
        // A namespace object with typed statics.
        let ns = |ret: *mut BuiltinGlobal,
                  name: string_view,
                  statics: *mut vector<BuiltinFunction, allocator<BuiltinFunction>>,
                  properties: *mut vector<string_view, allocator<string_view>>| {
            *ret = BuiltinGlobal {
                name,
                type_: js_type::OBJECT,
                constructible: false,
                instance_type: js_type::OBJECT,
                min_args: 0,
                max_args: 0,
                static_methods: vector::new_move(statics),
                static_properties: vector::new_move(properties),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            };
        };
        let enums = move |name: string_view, values: *mut vector<string_view, allocator<string_view>>| {
            vector::push_back_move_5(
                &raw mut (*this).enums,
                &mut rt::scoped(EnumList { name, values: vector::new_move(values) }).0,
            );
        };
        let bag = move |name: string_view, keys: *mut vector<OptionKey, allocator<OptionKey>>, min_keys: i32| {
            vector::push_back_move_5(
                &raw mut (*this).options,
                &mut rt::scoped(OptionsBag { name, keys: vector::new_move(keys), min_keys }).0,
            );
        };
        // A signature for a discovered path outside the static model.
        let discovered = move |path: string_view,
                               member: string_view,
                               prototype: bool,
                               result: JsType,
                               params: *mut vector<ArgSpec, allocator<ArgSpec>>| {
            vector::push_back_move_3(
                &raw mut (*this).discovered_signatures,
                &mut DiscoveredSignatureEntry {
                    path,
                    member,
                    prototype,
                    function: sig(member, result, &mut rt::scoped(vector::new_move(params)).0),
                },
            );
        };
        // --- enumerations and string formats --------------------------------------

        enums(
            string_view::of(c"TemporalUnit"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"year"),
                string_view::of(c"month"),
                string_view::of(c"week"),
                string_view::of(c"day"),
                string_view::of(c"hour"),
                string_view::of(c"minute"),
                string_view::of(c"second"),
                string_view::of(c"millisecond"),
                string_view::of(c"microsecond"),
                string_view::of(c"nanosecond"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalDateUnit"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"year"),
                string_view::of(c"month"),
                string_view::of(c"week"),
                string_view::of(c"day"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalTimeUnit"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"hour"),
                string_view::of(c"minute"),
                string_view::of(c"second"),
                string_view::of(c"millisecond"),
                string_view::of(c"microsecond"),
                string_view::of(c"nanosecond"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalRoundingMode"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"ceil"),
                string_view::of(c"floor"),
                string_view::of(c"expand"),
                string_view::of(c"trunc"),
                string_view::of(c"halfCeil"),
                string_view::of(c"halfFloor"),
                string_view::of(c"halfExpand"),
                string_view::of(c"halfTrunc"),
                string_view::of(c"halfEven"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalOverflow"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"constrain"),
                string_view::of(c"reject"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalDisambiguation"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"compatible"),
                string_view::of(c"earlier"),
                string_view::of(c"later"),
                string_view::of(c"reject"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalOffset"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"prefer"),
                string_view::of(c"use"),
                string_view::of(c"ignore"),
                string_view::of(c"reject"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalShowCalendar"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"auto"),
                string_view::of(c"always"),
                string_view::of(c"never"),
                string_view::of(c"critical"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalShowTimeZone"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"auto"),
                string_view::of(c"never"),
                string_view::of(c"critical"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalShowOffset"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"auto"),
                string_view::of(c"never"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TemporalDirection"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"next"),
                string_view::of(c"previous"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Calendar"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"iso8601"),
                string_view::of(c"gregory"),
                string_view::of(c"japanese"),
                string_view::of(c"buddhist"),
                string_view::of(c"chinese"),
                string_view::of(c"coptic"),
                string_view::of(c"dangi"),
                string_view::of(c"ethioaa"),
                string_view::of(c"ethiopic"),
                string_view::of(c"hebrew"),
                string_view::of(c"indian"),
                string_view::of(c"islamic-civil"),
                string_view::of(c"islamic-tbla"),
                string_view::of(c"islamic-umalqura"),
                string_view::of(c"persian"),
                string_view::of(c"roc"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"TimeZone"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"UTC"),
                string_view::of(c"Europe/Paris"),
                string_view::of(c"America/New_York"),
                string_view::of(c"Asia/Tokyo"),
                string_view::of(c"Asia/Kolkata"),
                string_view::of(c"Australia/Lord_Howe"),
                string_view::of(c"Pacific/Apia"),
                string_view::of(c"America/Sao_Paulo"),
                string_view::of(c"+05:30"),
                string_view::of(c"-08:00"),
                string_view::of(c"Etc/GMT+12"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"PlainDateString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"2024-01-31"),
                string_view::of(c"2020-02-29"),
                string_view::of(c"1970-01-01"),
                string_view::of(c"-000001-12-31"),
                string_view::of(c"+275760-09-13"),
                string_view::of(c"2024-01-31[u-ca=hebrew]"),
                string_view::of(c"2024-01-31T10:20:30"),
                string_view::of(c"20240131"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"PlainTimeString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"10:20:30"),
                string_view::of(c"00:00"),
                string_view::of(c"23:59:59.999999999"),
                string_view::of(c"T12:00"),
                string_view::of(c"12:34:56.789"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"PlainDateTimeString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"2024-01-31T10:20:30"),
                string_view::of(c"1970-01-01T00:00"),
                string_view::of(c"2020-02-29T23:59:59.5"),
                string_view::of(c"2024-03-10T02:30:00[u-ca=japanese]"),
                string_view::of(c"2024-01-31"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"PlainYearMonthString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"2024-01"),
                string_view::of(c"1970-12"),
                string_view::of(c"2024-02-29"),
                string_view::of(c"+275760-09"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"PlainMonthDayString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"01-31"),
                string_view::of(c"--02-29"),
                string_view::of(c"12-25"),
                string_view::of(c"2024-07-04"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"InstantString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"1970-01-01T00:00:00Z"),
                string_view::of(c"2024-01-31T10:20:30.123Z"),
                string_view::of(c"2024-01-31T10:20:30+01:00"),
                string_view::of(c"-271821-04-20T00:00Z"),
                string_view::of(c"2020-02-29T23:59:59.999999999Z"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"ZonedDateTimeString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"2024-01-31T10:20:30+01:00[Europe/Paris]"),
                string_view::of(c"1970-01-01T00:00Z[UTC]"),
                string_view::of(c"2024-03-31T03:30:00+02:00[Europe/Paris]"),
                string_view::of(c"2024-11-03T01:30:00-04:00[America/New_York]"),
                string_view::of(c"2024-01-31T10:20:30[Asia/Tokyo][u-ca=japanese]"),
            ])))
            .0,
        );
        // Days and smaller units only: a duration with years, months or weeks
        // needs a relativeTo option in compare, round and total.
        enums(
            string_view::of(c"DurationString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"P1Y2M3DT4H5M6S"),
                string_view::of(c"PT0S"),
                string_view::of(c"-P1D"),
                string_view::of(c"PT1.5H"),
                string_view::of(c"P3DT4H"),
                string_view::of(c"PT36H"),
                string_view::of(c"PT0.000000001S"),
                string_view::of(c"-PT2M30S"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Locale"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"en"),
                string_view::of(c"en-US"),
                string_view::of(c"de-DE"),
                string_view::of(c"ja-JP-u-ca-japanese"),
                string_view::of(c"ar-EG"),
                string_view::of(c"zh-Hant-TW"),
                string_view::of(c"fr-CA"),
                string_view::of(c"he-IL"),
                string_view::of(c"th-TH-u-nu-thai"),
                string_view::of(c"und"),
                string_view::of(c"sr-Latn-RS"),
                string_view::of(c"tr"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"LocaleLanguage"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"en"),
                string_view::of(c"de"),
                string_view::of(c"ja"),
                string_view::of(c"zh"),
                string_view::of(c"ar"),
                string_view::of(c"tr"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"LocaleScript"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"Latn"),
                string_view::of(c"Cyrl"),
                string_view::of(c"Hant"),
                string_view::of(c"Arab"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"LocaleRegion"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"US"),
                string_view::of(c"DE"),
                string_view::of(c"JP"),
                string_view::of(c"419"),
                string_view::of(c"BR"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"LocaleHourCycle"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"h11"),
                string_view::of(c"h12"),
                string_view::of(c"h23"),
                string_view::of(c"h24"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"LocaleCaseFirst"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"upper"),
                string_view::of(c"lower"),
                string_view::of(c"false"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"NumberingSystem"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"latn"),
                string_view::of(c"arab"),
                string_view::of(c"thai"),
                string_view::of(c"hanidec"),
                string_view::of(c"deva"),
                string_view::of(c"beng"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Collation"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"standard"),
                string_view::of(c"phonebk"),
                string_view::of(c"pinyin"),
                string_view::of(c"emoji"),
                string_view::of(c"eor"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"NormalizationForm"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"NFC"),
                string_view::of(c"NFD"),
                string_view::of(c"NFKC"),
                string_view::of(c"NFKD"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Base64String"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
                string_view::of(c"AA=="),
                string_view::of(c"SGVsbG8="),
                string_view::of(c"SGVsbG8"),
                string_view::of(c"Zm9vYmFy"),
                string_view::of(c"_-8"),
                string_view::of(c"AQID"),
                string_view::of(c"////"),
                string_view::of(c"YWJj ZGVm"),
                string_view::of(c"QQ"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"HexString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
                string_view::of(c"00"),
                string_view::of(c"deadbeef"),
                string_view::of(c"0aFF"),
                string_view::of(c"0123456789abcdef"),
                string_view::of(c"ff00ff00ff00"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Base64Alphabet"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"base64"),
                string_view::of(c"base64url"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"Base64LastChunk"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"loose"),
                string_view::of(c"strict"),
                string_view::of(c"stop-before-partial"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"DateString"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"2024-01-31"),
                string_view::of(c"2024-01-31T10:20:30Z"),
                string_view::of(c"Tue Mar 01 2022"),
                string_view::of(c"1970-01-01T00:00:00.000+01:00"),
                string_view::of(c"December 17, 1995 03:24:00"),
                string_view::of(c"2024-02-30"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"IteratorZipMode"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"shortest"),
                string_view::of(c"longest"),
                string_view::of(c"strict"),
            ])))
            .0,
        );
        // --- options bags ---------------------------------------------------------

        // Fuzzilli: jsTemporalRoundTo, jsTemporalToStringSettings and the other
        // settings objects (JavaScriptEnvironment.swift, the OptionsBag section).
        bag(
            string_view::of(c"TemporalRoundTo"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"smallestUnit"),
                        value: enum_(string_view::of(c"TemporalTimeUnit")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingMode"),
                        value: enum_(string_view::of(c"TemporalRoundingMode")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingIncrement"),
                        value: environment::range(1, 1),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalDurationRound"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"largestUnit"),
                        value: enum_(string_view::of(c"TemporalTimeUnit")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"smallestUnit"),
                        value: enum_(string_view::of(c"TemporalTimeUnit")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingMode"),
                        value: enum_(string_view::of(c"TemporalRoundingMode")),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalDurationTotal"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[OptionKey {
                    key: string_view::of(c"unit"),
                    value: enum_(string_view::of(c"TemporalTimeUnit")),
                    required: false,
                }]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalDifference"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"largestUnit"),
                        value: enum_(string_view::of(c"TemporalTimeUnit")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingMode"),
                        value: enum_(string_view::of(c"TemporalRoundingMode")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalDateDifference"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"largestUnit"),
                        value: enum_(string_view::of(c"TemporalDateUnit")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingMode"),
                        value: enum_(string_view::of(c"TemporalRoundingMode")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalToString"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"fractionalSecondDigits"),
                        value: environment::range(0, 9),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"roundingMode"),
                        value: enum_(string_view::of(c"TemporalRoundingMode")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"calendarName"),
                        value: enum_(string_view::of(c"TemporalShowCalendar")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalZonedToString"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"fractionalSecondDigits"),
                        value: environment::range(0, 9),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"calendarName"),
                        value: enum_(string_view::of(c"TemporalShowCalendar")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"timeZoneName"),
                        value: enum_(string_view::of(c"TemporalShowTimeZone")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"offset"),
                        value: enum_(string_view::of(c"TemporalShowOffset")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalOverflowOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[OptionKey {
                    key: string_view::of(c"overflow"),
                    value: enum_(string_view::of(c"TemporalOverflow")),
                    required: false,
                }]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalZonedOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"disambiguation"),
                        value: enum_(string_view::of(c"TemporalDisambiguation")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"offset"),
                        value: enum_(string_view::of(c"TemporalOffset")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"overflow"),
                        value: enum_(string_view::of(c"TemporalOverflow")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"TemporalDurationLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"years"), value: environment::range(0, 3), required: false },
                    OptionKey { key: string_view::of(c"months"), value: environment::range(0, 14), required: false },
                    OptionKey { key: string_view::of(c"weeks"), value: environment::range(0, 5), required: false },
                    OptionKey { key: string_view::of(c"days"), value: environment::range(0, 40), required: false },
                    OptionKey { key: string_view::of(c"hours"), value: environment::range(0, 30), required: false },
                    OptionKey { key: string_view::of(c"minutes"), value: environment::range(0, 90), required: false },
                    OptionKey { key: string_view::of(c"seconds"), value: environment::range(0, 90), required: false },
                    OptionKey {
                        key: string_view::of(c"milliseconds"),
                        value: environment::range(0, 1500),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"microseconds"),
                        value: environment::range(0, 1500),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"nanoseconds"),
                        value: environment::range(0, 1500),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalTimeDurationLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"hours"), value: environment::range(0, 30), required: false },
                    OptionKey { key: string_view::of(c"minutes"), value: environment::range(0, 90), required: false },
                    OptionKey { key: string_view::of(c"seconds"), value: environment::range(0, 90), required: false },
                    OptionKey {
                        key: string_view::of(c"milliseconds"),
                        value: environment::range(0, 1500),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"nanoseconds"),
                        value: environment::range(0, 1500),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalDateLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"year"), value: environment::range(1900, 2100), required: false },
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                    OptionKey { key: string_view::of(c"day"), value: environment::range(1, 28), required: false },
                    OptionKey {
                        key: string_view::of(c"calendar"),
                        value: enum_(string_view::of(c"Calendar")),
                        required: false,
                    },
                ]),
            ))
            .0,
            3,
        );
        bag(
            string_view::of(c"TemporalDateFields"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"year"), value: environment::range(1900, 2100), required: false },
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                    OptionKey { key: string_view::of(c"day"), value: environment::range(1, 31), required: false },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalTimeLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"hour"), value: environment::range(0, 23), required: false },
                    OptionKey { key: string_view::of(c"minute"), value: environment::range(0, 59), required: false },
                    OptionKey { key: string_view::of(c"second"), value: environment::range(0, 59), required: false },
                    OptionKey {
                        key: string_view::of(c"millisecond"),
                        value: environment::range(0, 999),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"nanosecond"),
                        value: environment::range(0, 999),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalDateTimeLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"year"), value: environment::range(1900, 2100), required: false },
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                    OptionKey { key: string_view::of(c"day"), value: environment::range(1, 28), required: false },
                    OptionKey { key: string_view::of(c"hour"), value: environment::range(0, 23), required: false },
                    OptionKey { key: string_view::of(c"minute"), value: environment::range(0, 59), required: false },
                    OptionKey { key: string_view::of(c"second"), value: environment::range(0, 59), required: false },
                ]),
            ))
            .0,
            3,
        );
        bag(
            string_view::of(c"TemporalYearMonthLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"year"), value: environment::range(1900, 2100), required: false },
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                ]),
            ))
            .0,
            2,
        );
        bag(
            string_view::of(c"TemporalYearMonthDurationLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"years"), value: environment::range(0, 3), required: false },
                    OptionKey { key: string_view::of(c"months"), value: environment::range(0, 14), required: false },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"TemporalMonthDayLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                    OptionKey { key: string_view::of(c"day"), value: environment::range(1, 28), required: false },
                ]),
            ))
            .0,
            2,
        );
        bag(
            string_view::of(c"TemporalZonedLike"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey { key: string_view::of(c"year"), value: environment::range(1900, 2100), required: false },
                    OptionKey { key: string_view::of(c"month"), value: environment::range(1, 12), required: false },
                    OptionKey { key: string_view::of(c"day"), value: environment::range(1, 28), required: false },
                    OptionKey { key: string_view::of(c"hour"), value: environment::range(0, 23), required: false },
                    OptionKey {
                        key: string_view::of(c"timeZone"),
                        value: enum_(string_view::of(c"TimeZone")),
                        required: false,
                    },
                ]),
            ))
            .0,
            5,
        );
        bag(
            string_view::of(c"TemporalToZonedOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"timeZone"),
                        value: enum_(string_view::of(c"TimeZone")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"plainTime"),
                        value: enum_(string_view::of(c"PlainTimeString")),
                        required: false,
                    },
                ]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"IntlLocaleOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"language"),
                        value: enum_(string_view::of(c"LocaleLanguage")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"script"),
                        value: enum_(string_view::of(c"LocaleScript")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"region"),
                        value: enum_(string_view::of(c"LocaleRegion")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"calendar"),
                        value: enum_(string_view::of(c"Calendar")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"collation"),
                        value: enum_(string_view::of(c"Collation")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"hourCycle"),
                        value: enum_(string_view::of(c"LocaleHourCycle")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"caseFirst"),
                        value: enum_(string_view::of(c"LocaleCaseFirst")),
                        required: false,
                    },
                    OptionKey { key: string_view::of(c"numeric"), value: of(js_type::BOOLEAN), required: false },
                    OptionKey {
                        key: string_view::of(c"numberingSystem"),
                        value: enum_(string_view::of(c"NumberingSystem")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"ToBase64Options"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"alphabet"),
                        value: enum_(string_view::of(c"Base64Alphabet")),
                        required: false,
                    },
                    OptionKey { key: string_view::of(c"omitPadding"), value: of(js_type::BOOLEAN), required: false },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"FromBase64Options"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[
                    OptionKey {
                        key: string_view::of(c"alphabet"),
                        value: enum_(string_view::of(c"Base64Alphabet")),
                        required: false,
                    },
                    OptionKey {
                        key: string_view::of(c"lastChunkHandling"),
                        value: enum_(string_view::of(c"Base64LastChunk")),
                        required: false,
                    },
                ]),
            ))
            .0,
            0,
        );
        bag(
            string_view::of(c"BufferOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[OptionKey {
                    key: string_view::of(c"maxByteLength"),
                    value: environment::range(64, 256),
                    required: false,
                }]),
            ))
            .0,
            1,
        );
        bag(
            string_view::of(c"IteratorZipOptions"),
            &mut rt::scoped(vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                initializer_list::of(&[OptionKey {
                    key: string_view::of(c"mode"),
                    value: enum_(string_view::of(c"IteratorZipMode")),
                    required: false,
                }]),
            ))
            .0,
            0,
        );
        // --- DataView (gap report section (d), row 1)
        // -------------------------------

        // Fuzzilli: jsDataViews and jsDataViewConstructor. A new view starts at
        // byte 0 to 4 of a buffer of 16 bytes or more, so offsets 0 to 4 fit
        // every access.
        {
            rt::scoped!(vector<BuiltinFunction, allocator<BuiltinFunction>>, list = vector::<BuiltinFunction, allocator<BuiltinFunction>>::new());
            for i in 0..rt::len(ADD_TYPED_MODEL_GET.p()) {
                let big = i >= 9;
                let byte = i < 2;
                {
                    let mut t = rt::room!([ArgSpec; 1]);
                    let mut t_2 = rt::room!([ArgSpec; 2]);
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(*(ADD_TYPED_MODEL_GET.p() as *const *const i8).add(i)),
                            if big { js_type::BIGINT } else { js_type::NUMBER },
                            &mut rt::scoped(if byte {
                                t = [environment::range(0, 4)];
                                vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t),
                                )
                            } else {
                                t_2 = [environment::range(0, 4), opt(of(js_type::BOOLEAN))];
                                vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t_2),
                                )
                            })
                            .0,
                        ),
                    );
                }
                let value: ArgSpec = if big { of(js_type::BIGINT) } else { of(js_type::NUMBER) };
                {
                    let mut t = rt::room!([ArgSpec; 2]);
                    let mut t_2 = rt::room!([ArgSpec; 3]);
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(*(ADD_TYPED_MODEL_SET.p() as *const *const i8).add(i)),
                            js_type::NULLISH,
                            &mut rt::scoped(if byte {
                                t = [environment::range(0, 4), value];
                                vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t),
                                )
                            } else {
                                t_2 = [environment::range(0, 4), value, opt(of(js_type::BOOLEAN))];
                                vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t_2),
                                )
                            })
                            .0,
                        ),
                    );
                }
            }
            methods(
                js_type::DATA_VIEW,
                &mut rt::scoped(vector::new_move(&raw mut list)).0,
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    string_view::of(c"buffer"),
                    string_view::of(c"byteLength"),
                    string_view::of(c"byteOffset"),
                ])))
                .0,
            );
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
                rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
                rt::temp!(t_4, BuiltinGlobal);
                constructor(
                    t_4.p(),
                    string_view::of(c"DataView"),
                    js_type::DATA_VIEW,
                    {
                        t = [environment::instance(js_type::ARRAY_BUFFER), opt(environment::range(0, 4))];
                        *t_2.p() =
                            vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                                ArgSpec,
                            >::of(
                                &raw const t
                            ));
                        t_2.live()
                    },
                    {
                        *t_3.p() = vector::new();
                        t_3.live()
                    },
                );
                declare(t_4.live());
            }
        }
        // --- ArrayBuffer and SharedArrayBuffer
        // --------------------------------------

        // Fuzzilli: jsArrayBuffers, jsSharedArrayBuffers. resize and grow need a
        // resizable buffer: the ResizableBuffer generators call them.
        methods(
            js_type::ARRAY_BUFFER,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"slice"),
                    js_type::ARRAY_BUFFER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(index()), opt(index())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"transfer"),
                    js_type::ARRAY_BUFFER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(length())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"transferToFixedLength"),
                    js_type::ARRAY_BUFFER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(length())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"sliceToImmutable"),
                    js_type::ARRAY_BUFFER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(index()), opt(index())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"transferToImmutable"),
                    js_type::ARRAY_BUFFER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(length())]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::SHARED_ARRAY_BUFFER,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[sig(
                string_view::of(c"slice"),
                js_type::SHARED_ARRAY_BUFFER,
                &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                    initializer_list::of(&[opt(index()), opt(index())]),
                ))
                .0,
            )])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"byteLength"),
                string_view::of(c"maxByteLength"),
                string_view::of(c"growable"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_7, BuiltinGlobal);
            constructor(
                t_7.p(),
                string_view::of(c"ArrayBuffer"),
                js_type::ARRAY_BUFFER,
                {
                    t = [environment::range(16, 64), opt(options(string_view::of(c"BufferOptions")))];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_5 =
                        [sig(string_view::of(c"isView"), js_type::BOOLEAN, {
                            t_3 = [any()];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        })];
                    *t_6.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_5));
                    t_6.live()
                },
            );
            declare(t_7.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_4, BuiltinGlobal);
            constructor(
                t_4.p(),
                string_view::of(c"SharedArrayBuffer"),
                js_type::SHARED_ARRAY_BUFFER,
                {
                    t = [environment::range(16, 64), opt(options(string_view::of(c"BufferOptions")))];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    *t_3.p() = vector::new();
                    t_3.live()
                },
            );
            declare(t_4.live());
        }
        // --- Atomics (row 10)
        // -------------------------------------------------------

        // Fuzzilli: jsAtomicsObject. The array is a new Int32Array or a visible
        // typed array, so that most calls are valid.
        {
            rt::scoped!(vector<BuiltinFunction, allocator<BuiltinFunction>>, list = vector::<BuiltinFunction, allocator<BuiltinFunction>>::new());
            {
                rt::local!(t, [*const i8; 7]);
                *(t as *mut *const i8) = c"add".as_ptr();
                *(t as *mut *const i8).add(1) = c"and".as_ptr();
                *(t as *mut *const i8).add(2) = c"exchange".as_ptr();
                *(t as *mut *const i8).add(3) = c"or".as_ptr();
                *(t as *mut *const i8).add(4) = c"store".as_ptr();
                *(t as *mut *const i8).add(5) = c"sub".as_ptr();
                *(t as *mut *const i8).add(6) = c"xor".as_ptr();
                let range = initializer_list::<*const i8>::of(t);
                for op in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(op),
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[
                                    environment::instance(js_type::TYPED_ARRAY),
                                    environment::range(0, 3),
                                    of(js_type::NUMBER),
                                ]),
                            ))
                            .0,
                        ),
                    );
                }
            }
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"load"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TYPED_ARRAY), environment::range(0, 3)]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"compareExchange"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TYPED_ARRAY),
                            environment::range(0, 3),
                            of(js_type::NUMBER),
                            of(js_type::NUMBER),
                        ]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"isLockFree"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::range(1, 8)]),
                    ))
                    .0,
                ),
            );
            {
                rt::temp!(t, vector<BuiltinFunction, allocator<BuiltinFunction>>);
                rt::temp!(t_2, vector<string_view, allocator<string_view>>);
                rt::temp!(t_3, BuiltinGlobal);
                ns(
                    t_3.p(),
                    string_view::of(c"Atomics"),
                    {
                        *t.p() = vector::new_move(&raw mut list);
                        t.live()
                    },
                    {
                        *t_2.p() = vector::new();
                        t_2.live()
                    },
                );
                declare(t_3.live());
            }
        }
        // --- Map, Set and the weak collections (row 6) -----------------------------

        // Fuzzilli: jsMaps, jsSets, jsWeakMaps, jsWeakSets, jsWeakRefs and
        // jsFinalizationRegistrys.
        methods(
            js_type::MAP,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"forEach"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(3), opt(any())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"getOrInsert"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[any(), any()]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"getOrInsertComputed"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[any(), callback(1)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"keys"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"values"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"entries"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::SET,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"union"),
                    js_type::SET,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"intersection"),
                    js_type::SET,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"difference"),
                    js_type::SET,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"symmetricDifference"),
                    js_type::SET,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"isSubsetOf"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"isSupersetOf"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"isDisjointFrom"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::SET)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"forEach"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(3), opt(any())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"keys"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"values"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"entries"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_7, BuiltinGlobal);
            constructor(
                t_7.p(),
                string_view::of(c"Map"),
                js_type::MAP,
                {
                    t = [opt(iterable(js_type::ARRAY))];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_5 =
                        [sig(string_view::of(c"groupBy"), js_type::MAP, {
                            t_3 = [iterable(js_type::UNKNOWN), callback(2)];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        })];
                    *t_6.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_5));
                    t_6.live()
                },
            );
            declare(t_7.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_4, BuiltinGlobal);
            constructor(
                t_4.p(),
                string_view::of(c"Set"),
                js_type::SET,
                {
                    t = [opt(iterable(js_type::UNKNOWN))];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    *t_3.p() = vector::new();
                    t_3.live()
                },
            );
            declare(t_4.live());
        }
        // Keys of the weak collections are objects or non-registered symbols.
        methods(
            js_type::WEAK_MAP,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"get"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"set"),
                    js_type::WEAK_MAP,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT), any()]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"has"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"delete"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"getOrInsert"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT), any()]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"getOrInsertComputed"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT), callback(1)]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::WEAK_SET,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"add"),
                    js_type::WEAK_SET,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"has"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"delete"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::WEAK_REF,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[sig(
                string_view::of(c"deref"),
                js_type::UNKNOWN,
                &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
            )])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::FINALIZATION_REGISTRY,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"register"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT), any(), opt(of(js_type::OBJECT))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"unregister"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::OBJECT)]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        {
            rt::temp!(t, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_2, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_3, BuiltinGlobal);
            constructor(
                t_3.p(),
                string_view::of(c"WeakMap"),
                js_type::WEAK_MAP,
                {
                    *t.p() = vector::new();
                    t.live()
                },
                {
                    *t_2.p() = vector::new();
                    t_2.live()
                },
            );
            declare(t_3.live());
        }
        {
            rt::temp!(t, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_2, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_3, BuiltinGlobal);
            constructor(
                t_3.p(),
                string_view::of(c"WeakSet"),
                js_type::WEAK_SET,
                {
                    *t.p() = vector::new();
                    t.live()
                },
                {
                    *t_2.p() = vector::new();
                    t_2.live()
                },
            );
            declare(t_3.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_4, BuiltinGlobal);
            constructor(
                t_4.p(),
                string_view::of(c"WeakRef"),
                js_type::WEAK_REF,
                {
                    t = [of(js_type::OBJECT)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    *t_3.p() = vector::new();
                    t_3.live()
                },
            );
            declare(t_4.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_4, BuiltinGlobal);
            constructor(
                t_4.p(),
                string_view::of(c"FinalizationRegistry"),
                js_type::FINALIZATION_REGISTRY,
                {
                    t = [callback(1)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    *t_3.p() = vector::new();
                    t_3.live()
                },
            );
            declare(t_4.live());
        }
        // --- Iterator helpers (row 4) ----------------------------------------------

        // Fuzzilli: jsIterator and jsIteratorConstructor. Iterator itself is
        // abstract: CodeGen makes iterators with Iterator.from or values().
        methods(
            js_type::ITERATOR,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"next"),
                    js_type::OBJECT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(any())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"return"),
                    js_type::OBJECT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(any())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"map"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"filter"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"take"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[length()]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"drop"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[length()]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"flatMap"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"reduce"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(3), opt(any())]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toArray"),
                    js_type::ARRAY,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"forEach"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"some"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"every"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"find"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(2)]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"done"),
                string_view::of(c"value"),
            ])))
            .0,
        );
        declare(
            &mut rt::scoped(BuiltinGlobal {
                name: string_view::of(c"Iterator"),
                type_: js_type::CLASS,
                constructible: false,
                instance_type: js_type::ITERATOR,
                min_args: 0,
                max_args: 0,
                static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                    sig(
                        string_view::of(c"from"),
                        js_type::ITERATOR,
                        &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                            initializer_list::of(&[iterable(js_type::UNKNOWN)]),
                        ))
                        .0,
                    ),
                    sig(
                        string_view::of(c"concat"),
                        js_type::ITERATOR,
                        &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                            initializer_list::of(&[iterable(js_type::UNKNOWN), rest(iterable(js_type::UNKNOWN))]),
                        ))
                        .0,
                    ),
                    sig(
                        string_view::of(c"zip"),
                        js_type::ITERATOR,
                        &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                            initializer_list::of(&[
                                iterable(js_type::ARRAY),
                                opt(options(string_view::of(c"IteratorZipOptions"))),
                            ]),
                        ))
                        .0,
                    ),
                ])),
                static_properties: vector::from_initializer_list(initializer_list::of(&[string_view::of(
                    c"prototype",
                )])),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            })
            .0,
        );
        // Typed arrays, arrays and strings return iterators too.
        methods(
            js_type::ARRAY,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"keys"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"values"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"entries"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        methods(
            js_type::TYPED_ARRAY,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"keys"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"values"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"entries"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        // --- DisposableStack and AsyncDisposableStack (row 8) ----------------------

        // Fuzzilli: jsDisposableStacks and jsAsyncDisposableStacks. use() needs a
        // disposable or null: a null or undefined value is always valid.
        methods(
            js_type::DISPOSABLE_STACK,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"use"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::NULLISH)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"adopt"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[any(), callback(1)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"defer"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(0)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"move"),
                    js_type::DISPOSABLE_STACK,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"dispose"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[string_view::of(c"disposed")]))).0,
        );
        methods(
            js_type::ASYNC_DISPOSABLE_STACK,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"use"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::NULLISH)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"adopt"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[any(), callback(1)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"defer"),
                    js_type::NULLISH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(0)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"move"),
                    js_type::ASYNC_DISPOSABLE_STACK,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"disposeAsync"),
                    js_type::PROMISE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[string_view::of(c"disposed")]))).0,
        );
        {
            rt::temp!(t, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_2, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_3, BuiltinGlobal);
            constructor(
                t_3.p(),
                string_view::of(c"DisposableStack"),
                js_type::DISPOSABLE_STACK,
                {
                    *t.p() = vector::new();
                    t.live()
                },
                {
                    *t_2.p() = vector::new();
                    t_2.live()
                },
            );
            declare(t_3.live());
        }
        {
            rt::temp!(t, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_2, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_3, BuiltinGlobal);
            constructor(
                t_3.p(),
                string_view::of(c"AsyncDisposableStack"),
                js_type::ASYNC_DISPOSABLE_STACK,
                {
                    *t.p() = vector::new();
                    t.live()
                },
                {
                    *t_2.p() = vector::new();
                    t_2.live()
                },
            );
            declare(t_3.live());
        }
        // --- Date (row 5)
        // -----------------------------------------------------------

        // Fuzzilli: jsDate and jsDateConstructor.
        {
            rt::scoped!(vector<BuiltinFunction, allocator<BuiltinFunction>>, list = vector::<BuiltinFunction, allocator<BuiltinFunction>>::new());
            {
                rt::local!(t, [*const i8; 20]);
                *(t as *mut *const i8) = c"getDate".as_ptr();
                *(t as *mut *const i8).add(1) = c"getDay".as_ptr();
                *(t as *mut *const i8).add(2) = c"getFullYear".as_ptr();
                *(t as *mut *const i8).add(3) = c"getHours".as_ptr();
                *(t as *mut *const i8).add(4) = c"getMilliseconds".as_ptr();
                *(t as *mut *const i8).add(5) = c"getMinutes".as_ptr();
                *(t as *mut *const i8).add(6) = c"getMonth".as_ptr();
                *(t as *mut *const i8).add(7) = c"getSeconds".as_ptr();
                *(t as *mut *const i8).add(8) = c"getTime".as_ptr();
                *(t as *mut *const i8).add(9) = c"getTimezoneOffset".as_ptr();
                *(t as *mut *const i8).add(10) = c"getUTCDate".as_ptr();
                *(t as *mut *const i8).add(11) = c"getUTCDay".as_ptr();
                *(t as *mut *const i8).add(12) = c"getUTCFullYear".as_ptr();
                *(t as *mut *const i8).add(13) = c"getUTCHours".as_ptr();
                *(t as *mut *const i8).add(14) = c"getUTCMilliseconds".as_ptr();
                *(t as *mut *const i8).add(15) = c"getUTCMinutes".as_ptr();
                *(t as *mut *const i8).add(16) = c"getUTCMonth".as_ptr();
                *(t as *mut *const i8).add(17) = c"getUTCSeconds".as_ptr();
                *(t as *mut *const i8).add(18) = c"getYear".as_ptr();
                *(t as *mut *const i8).add(19) = c"valueOf".as_ptr();
                let range = initializer_list::<*const i8>::of(t);
                for getter in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(getter),
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                        ),
                    );
                }
            }
            {
                rt::local!(t, [*const i8; 6]);
                *(t as *mut *const i8) = c"toDateString".as_ptr();
                *(t as *mut *const i8).add(1) = c"toTimeString".as_ptr();
                *(t as *mut *const i8).add(2) = c"toString".as_ptr();
                *(t as *mut *const i8).add(3) = c"toUTCString".as_ptr();
                *(t as *mut *const i8).add(4) = c"toGMTString".as_ptr();
                *(t as *mut *const i8).add(5) = c"toJSON".as_ptr();
                let range = initializer_list::<*const i8>::of(t);
                for to in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(to),
                            js_type::STRING,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                        ),
                    );
                }
            }
            {
                let mut t = rt::room!([*const i8; 3]);
                *(&raw mut t as *mut *const i8) = c"toLocaleString".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"toLocaleDateString".as_ptr();
                *(&raw mut t as *mut *const i8).add(2) = c"toLocaleTimeString".as_ptr();
                let range = initializer_list::<*const i8>::of(&raw mut t);
                for to in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(to),
                            js_type::STRING,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                            ))
                            .0,
                        ),
                    );
                }
            }
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"setTime"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[int()]),
                    ))
                    .0,
                ),
            );
            {
                let mut t = rt::room!([*const i8; 2]);
                *(&raw mut t as *mut *const i8) = c"set".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"setUTC".as_ptr();
                let range = initializer_list::<*const i8>::of(&raw mut t);
                for prefix in rt::values(range.begin(), range.end()) {
                    let p = string_view::from_value(prefix);
                    let utc = p.size() > 3;
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc {
                                string_view::of(c"setUTCMilliseconds")
                            } else {
                                string_view::of(c"setMilliseconds")
                            },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[environment::range(0, 999)]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCSeconds") } else { string_view::of(c"setSeconds") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[environment::range(0, 59), opt(environment::range(0, 999))]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCMinutes") } else { string_view::of(c"setMinutes") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[
                                    environment::range(0, 59),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 999)),
                                ]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCHours") } else { string_view::of(c"setHours") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[
                                    environment::range(0, 23),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 999)),
                                ]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCDate") } else { string_view::of(c"setDate") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[environment::range(1, 31)]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCMonth") } else { string_view::of(c"setMonth") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[environment::range(0, 11), opt(environment::range(1, 31))]),
                            ))
                            .0,
                        ),
                    );
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            if utc { string_view::of(c"setUTCFullYear") } else { string_view::of(c"setFullYear") },
                            js_type::NUMBER,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[
                                    environment::range(1900, 2100),
                                    opt(environment::range(0, 11)),
                                    opt(environment::range(1, 31)),
                                ]),
                            ))
                            .0,
                        ),
                    );
                }
            }
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"setYear"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::range(0, 199)]),
                    ))
                    .0,
                ),
            );
            methods(
                js_type::DATE,
                &mut rt::scoped(vector::new_move(&raw mut list)).0,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            );
            {
                let mut t = rt::room!([ArgSpec; 7]);
                rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
                rt::temp!(t_3, vector<ArgSpec, allocator<ArgSpec>>);
                let mut t_4 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_5, vector<ArgSpec, allocator<ArgSpec>>);
                let mut t_6 = rt::room!([ArgSpec; 7]);
                rt::temp!(t_7, vector<ArgSpec, allocator<ArgSpec>>);
                let mut t_8 = rt::room!([BuiltinFunction; 3]);
                rt::temp!(t_9, vector<BuiltinFunction, allocator<BuiltinFunction>>);
                rt::temp!(t_10, BuiltinGlobal);
                constructor(
                    t_10.p(),
                    string_view::of(c"Date"),
                    js_type::DATE,
                    {
                        t = [
                            opt(environment::range(1900, 2100)),
                            opt(environment::range(0, 11)),
                            opt(environment::range(1, 31)),
                            opt(environment::range(0, 23)),
                            opt(environment::range(0, 59)),
                            opt(environment::range(0, 59)),
                            opt(environment::range(0, 999)),
                        ];
                        *t_2.p() =
                            vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                                ArgSpec,
                            >::of(
                                &raw const t
                            ));
                        t_2.live()
                    },
                    {
                        t_8 = [
                            sig(string_view::of(c"now"), js_type::NUMBER, {
                                *t_3.p() = vector::new();
                                t_3.live()
                            }),
                            sig(string_view::of(c"parse"), js_type::NUMBER, {
                                t_4 = [enum_(string_view::of(c"DateString"))];
                                *t_5.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t_4),
                                );
                                t_5.live()
                            }),
                            sig(string_view::of(c"UTC"), js_type::NUMBER, {
                                t_6 = [
                                    environment::range(1900, 2100),
                                    opt(environment::range(0, 11)),
                                    opt(environment::range(1, 31)),
                                    opt(environment::range(0, 23)),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 999)),
                                ];
                                *t_7.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                    initializer_list::<ArgSpec>::of(&raw const t_6),
                                );
                                t_7.live()
                            }),
                        ];
                        *t_9.p() =
                            vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_8));
                        t_9.live()
                    },
                );
                declare(t_10.live());
            }
        }
        // --- Promise statics (row 9)
        // ------------------------------------------------

        // Fuzzilli: jsPromiseConstructor. The combinators take an iterable of
        // promises, thenables and values. Promise.reject() is left out: d8 counts
        // a rejection that nothing handles as a failure, so the call only wastes
        // an execution. The PromiseOps generator handles its rejections.
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_13, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_14 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_15, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_16 = rt::room!([BuiltinFunction; 7]);
            rt::temp!(t_17, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_18, BuiltinGlobal);
            constructor(
                t_18.p(),
                string_view::of(c"Promise"),
                js_type::PROMISE,
                {
                    t = [callback(2)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_16 = [
                        sig(string_view::of(c"resolve"), js_type::PROMISE, {
                            t_3 = [opt(any())];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"all"), js_type::PROMISE, {
                            t_5 = [iterable(js_type::PROMISE)];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                        sig(string_view::of(c"allSettled"), js_type::PROMISE, {
                            t_7 = [iterable(js_type::PROMISE)];
                            *t_8.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_7),
                            );
                            t_8.live()
                        }),
                        sig(string_view::of(c"any"), js_type::PROMISE, {
                            t_9 = [iterable(js_type::PROMISE)];
                            *t_10.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_9),
                            );
                            t_10.live()
                        }),
                        sig(string_view::of(c"race"), js_type::PROMISE, {
                            t_11 = [iterable(js_type::PROMISE)];
                            *t_12.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_11),
                            );
                            t_12.live()
                        }),
                        sig(string_view::of(c"withResolvers"), js_type::OBJECT, {
                            *t_13.p() = vector::new();
                            t_13.live()
                        }),
                        sig(string_view::of(c"try"), js_type::PROMISE, {
                            t_14 = [callback(1), rest(any())];
                            *t_15.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_14),
                            );
                            t_15.live()
                        }),
                    ];
                    *t_17.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_16));
                    t_17.live()
                },
            );
            declare(t_18.live());
        }
        let promise: *mut BuiltinGlobal = global(string_view::of(c"Promise"));
        if !promise.is_null() {
            erase_if_2(&raw mut (*promise).static_methods, |f: *const BuiltinFunction| {
                eq((*f).name, string_view::of(c"reject"))
            });
        }
        methods(
            js_type::PROMISE,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"then"),
                    js_type::PROMISE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(1), opt(callback(1))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"catch"),
                    js_type::PROMISE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(1)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"finally"),
                    js_type::PROMISE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[callback(0)]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
        );
        // --- JSON, BigInt, Proxy and the typed array constructors -----------------

        // Fuzzilli: jsJSONObject, jsBigIntConstructor, jsProxyConstructor and
        // jsTypedArrayConstructor. The JSON texts are valid, so parse() succeeds.
        enums(
            string_view::of(c"JsonText"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"{}"),
                string_view::of(c"[]"),
                string_view::of(c"[1,2,3]"),
                string_view::of(c"{\"a\":1,\"b\":[true,null]}"),
                string_view::of(c"\"str\""),
                string_view::of(c"1e3"),
                string_view::of(c"null"),
                string_view::of(c"{\"__proto__\":{\"x\":1}}"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"JsonPrimitive"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"1"),
                string_view::of(c"-0.5"),
                string_view::of(c"\"s\""),
                string_view::of(c"null"),
                string_view::of(c"true"),
                string_view::of(c"1e400"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 3]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_9 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_10, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_11, vector<string_view, allocator<string_view>>);
            rt::temp!(t_12, BuiltinGlobal);
            ns(
                t_12.p(),
                string_view::of(c"JSON"),
                {
                    t_9 = [
                        sig(string_view::of(c"parse"), js_type::UNKNOWN, {
                            t = [enum_(string_view::of(c"JsonText")), opt(callback(2))];
                            *t_2.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t),
                            );
                            t_2.live()
                        }),
                        sig(string_view::of(c"stringify"), js_type::STRING, {
                            t_3 = [any(), opt(callback(2)), opt(environment::range(0, 4))];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"rawJSON"), js_type::OBJECT, {
                            t_5 = [enum_(string_view::of(c"JsonPrimitive"))];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                        sig(string_view::of(c"isRawJSON"), js_type::BOOLEAN, {
                            t_7 = [any()];
                            *t_8.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_7),
                            );
                            t_8.live()
                        }),
                    ];
                    *t_10.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_9));
                    t_10.live()
                },
                {
                    *t_11.p() = vector::new();
                    t_11.live()
                },
            );
            declare(t_12.live());
        }
        let bigint: *mut BuiltinGlobal = global(string_view::of(c"BigInt"));
        if !bigint.is_null() {
            (*bigint).params = Self::keep_params(
                this,
                &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                    initializer_list::of(&[int()]),
                ))
                .0,
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_7, BuiltinGlobal);
            constructor(
                t_7.p(),
                string_view::of(c"Proxy"),
                js_type::OBJECT,
                {
                    t = [of(js_type::OBJECT), of(js_type::OBJECT)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_5 =
                        [sig(string_view::of(c"revocable"), js_type::OBJECT, {
                            t_3 = [of(js_type::OBJECT), of(js_type::OBJECT)];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        })];
                    *t_6.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_5));
                    t_6.live()
                },
            );
            declare(t_7.live());
        }
        {
            rt::local!(t, [*const i8; 12]);
            *(t as *mut *const i8) = c"Uint8Array".as_ptr();
            *(t as *mut *const i8).add(1) = c"Int8Array".as_ptr();
            *(t as *mut *const i8).add(2) = c"Uint8ClampedArray".as_ptr();
            *(t as *mut *const i8).add(3) = c"Int16Array".as_ptr();
            *(t as *mut *const i8).add(4) = c"Uint16Array".as_ptr();
            *(t as *mut *const i8).add(5) = c"Int32Array".as_ptr();
            *(t as *mut *const i8).add(6) = c"Uint32Array".as_ptr();
            *(t as *mut *const i8).add(7) = c"Float16Array".as_ptr();
            *(t as *mut *const i8).add(8) = c"Float32Array".as_ptr();
            *(t as *mut *const i8).add(9) = c"Float64Array".as_ptr();
            *(t as *mut *const i8).add(10) = c"BigInt64Array".as_ptr();
            *(t as *mut *const i8).add(11) = c"BigUint64Array".as_ptr();
            let range = initializer_list::<*const i8>::of(t);
            for name in rt::values(range.begin(), range.end()) {
                {
                    let mut t_2 = rt::room!([ArgSpec; 1]);
                    rt::temp!(t_3, vector<ArgSpec, allocator<ArgSpec>>);
                    rt::temp!(t_4, vector<BuiltinFunction, allocator<BuiltinFunction>>);
                    rt::temp!(t_5, BuiltinGlobal);
                    constructor(
                        t_5.p(),
                        string_view::from_value(name),
                        js_type::TYPED_ARRAY,
                        {
                            t_2 = [opt(length())];
                            *t_3.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_2),
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = vector::new();
                            t_4.live()
                        },
                    );
                    declare(t_5.live());
                }
            }
        }
        // --- Uint8Array base64 and hex (row 7) -------------------------------------

        // Fuzzilli: jsTypedArrayConstructor("Uint8Array") and the extra methods
        // of jsTypedArrays("Uint8Array"). Only Uint8Array has them, so the
        // methods are signatures for discovered paths, not methods of the coarse
        // typed array type.
        declare(
            &mut rt::scoped(BuiltinGlobal {
                name: string_view::of(c"Uint8Array"),
                type_: js_type::CLASS,
                constructible: true,
                instance_type: js_type::TYPED_ARRAY,
                min_args: 0,
                max_args: 3,
                static_methods: vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                    sig(
                        string_view::of(c"fromBase64"),
                        js_type::TYPED_ARRAY,
                        &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                            initializer_list::of(&[
                                enum_(string_view::of(c"Base64String")),
                                opt(options(string_view::of(c"FromBase64Options"))),
                            ]),
                        ))
                        .0,
                    ),
                    sig(
                        string_view::of(c"fromHex"),
                        js_type::TYPED_ARRAY,
                        &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                            initializer_list::of(&[enum_(string_view::of(c"HexString"))]),
                        ))
                        .0,
                    ),
                ])),
                static_properties: vector::new(),
                params: span::<ArgSpec, *const ArgSpec>::new(),
            })
            .0,
        );
        discovered(
            string_view::of(c"Uint8Array"),
            string_view::of(c"toBase64"),
            true,
            js_type::STRING,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[opt(options(string_view::of(c"ToBase64Options")))]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"Uint8Array"),
            string_view::of(c"toHex"),
            true,
            js_type::STRING,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
        );
        discovered(
            string_view::of(c"Uint8Array"),
            string_view::of(c"setFromBase64"),
            true,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[
                    enum_(string_view::of(c"Base64String")),
                    opt(options(string_view::of(c"FromBase64Options"))),
                ]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"Uint8Array"),
            string_view::of(c"setFromHex"),
            true,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[enum_(string_view::of(c"HexString"))]),
            ))
            .0,
        );
        // --- String: Annex B and the other methods (section (d), String row) ------

        // Fuzzilli: jsString. The Annex B methods wrap the string in HTML tags.
        {
            rt::scoped!(vector<BuiltinFunction, allocator<BuiltinFunction>>, list = vector::<BuiltinFunction, allocator<BuiltinFunction>>::new());
            {
                rt::local!(t, [*const i8; 14]);
                *(t as *mut *const i8) = c"big".as_ptr();
                *(t as *mut *const i8).add(1) = c"blink".as_ptr();
                *(t as *mut *const i8).add(2) = c"bold".as_ptr();
                *(t as *mut *const i8).add(3) = c"fixed".as_ptr();
                *(t as *mut *const i8).add(4) = c"italics".as_ptr();
                *(t as *mut *const i8).add(5) = c"small".as_ptr();
                *(t as *mut *const i8).add(6) = c"strike".as_ptr();
                *(t as *mut *const i8).add(7) = c"sub".as_ptr();
                *(t as *mut *const i8).add(8) = c"sup".as_ptr();
                *(t as *mut *const i8).add(9) = c"trimStart".as_ptr();
                *(t as *mut *const i8).add(10) = c"trimEnd".as_ptr();
                *(t as *mut *const i8).add(11) = c"trimLeft".as_ptr();
                *(t as *mut *const i8).add(12) = c"trimRight".as_ptr();
                *(t as *mut *const i8).add(13) = c"toWellFormed".as_ptr();
                let range = initializer_list::<*const i8>::of(t);
                for name in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(name),
                            js_type::STRING,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                        ),
                    );
                }
            }
            {
                let mut t = rt::room!([*const i8; 4]);
                *(&raw mut t as *mut *const i8) = c"anchor".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"fontcolor".as_ptr();
                *(&raw mut t as *mut *const i8).add(2) = c"fontsize".as_ptr();
                *(&raw mut t as *mut *const i8).add(3) = c"link".as_ptr();
                let range = initializer_list::<*const i8>::of(&raw mut t);
                for name in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(name),
                            js_type::STRING,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::of(&[opt(of(js_type::STRING))]),
                            ))
                            .0,
                        ),
                    );
                }
            }
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"lastIndexOf"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::STRING), opt(index())]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"toLocaleLowerCase"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"toLocaleUpperCase"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"normalize"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"NormalizationForm")))]),
                    ))
                    .0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"matchAll"),
                    js_type::ITERATOR,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::REGEXP)]),
                    ))
                    .0,
                ),
            );
            methods(
                js_type::STRING,
                &mut rt::scoped(vector::new_move(&raw mut list)).0,
                &mut rt::scoped(vector::<string_view, allocator<string_view>>::new()).0,
            );
        }
        // --- Temporal (row 3)
        // -------------------------------------------------------

        // Fuzzilli: jsTemporalObject, jsTemporalNow and the 8 Temporal types with
        // their constructors. The arguments stay in range: a constructor gets
        // valid fields, from() gets a valid string or property bag.
        let duration_like = options(string_view::of(c"TemporalDurationLike"));
        let time_duration_like = options(string_view::of(c"TemporalTimeDurationLike"));
        methods(
            js_type::TEMPORAL_DURATION,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"negated"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"abs"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"round"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalDurationRound"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"total"),
                    js_type::NUMBER,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalDurationTotal"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"years"),
                string_view::of(c"months"),
                string_view::of(c"weeks"),
                string_view::of(c"days"),
                string_view::of(c"hours"),
                string_view::of(c"minutes"),
                string_view::of(c"seconds"),
                string_view::of(c"milliseconds"),
                string_view::of(c"microseconds"),
                string_view::of(c"nanoseconds"),
                string_view::of(c"sign"),
                string_view::of(c"blank"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 10]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.Duration"),
                js_type::TEMPORAL_DURATION,
                {
                    t = [
                        opt(environment::range(0, 0)),
                        opt(environment::range(0, 0)),
                        opt(environment::range(0, 0)),
                        opt(environment::range(0, 40)),
                        opt(environment::range(0, 30)),
                        opt(environment::range(0, 90)),
                        opt(environment::range(0, 90)),
                        opt(environment::range(0, 1500)),
                        opt(environment::range(0, 1500)),
                        opt(environment::range(0, 1500)),
                    ];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_DURATION, {
                            t_3 = [enum_(string_view::of(c"DurationString"))];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_DURATION),
                                environment::instance(js_type::TEMPORAL_DURATION),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        methods(
            js_type::TEMPORAL_INSTANT,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_INSTANT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_INSTANT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_INSTANT),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_INSTANT),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"round"),
                    js_type::TEMPORAL_INSTANT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalRoundTo"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_INSTANT)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toZonedDateTimeISO"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"TimeZone"))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"epochMilliseconds"),
                string_view::of(c"epochNanoseconds"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_11 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_12, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_13, BuiltinGlobal);
            constructor(
                t_13.p(),
                string_view::of(c"Temporal.Instant"),
                js_type::TEMPORAL_INSTANT,
                {
                    t = [of(js_type::BIGINT)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_11 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_INSTANT, {
                            t_3 = [enum_(string_view::of(c"InstantString"))];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"fromEpochMilliseconds"), js_type::TEMPORAL_INSTANT, {
                            t_5 = [int()];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                        sig(string_view::of(c"fromEpochNanoseconds"), js_type::TEMPORAL_INSTANT, {
                            t_7 = [of(js_type::BIGINT)];
                            *t_8.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_7),
                            );
                            t_8.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_9 = [
                                environment::instance(js_type::TEMPORAL_INSTANT),
                                environment::instance(js_type::TEMPORAL_INSTANT),
                            ];
                            *t_10.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_9),
                            );
                            t_10.live()
                        }),
                    ];
                    *t_12.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_11));
                    t_12.live()
                },
            );
            declare(t_13.live());
        }
        methods(
            js_type::TEMPORAL_PLAIN_TIME,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[time_duration_like]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalTimeLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"round"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalRoundTo"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_TIME)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"hour"),
                string_view::of(c"minute"),
                string_view::of(c"second"),
                string_view::of(c"millisecond"),
                string_view::of(c"microsecond"),
                string_view::of(c"nanosecond"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 6]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.PlainTime"),
                js_type::TEMPORAL_PLAIN_TIME,
                {
                    t = [
                        opt(environment::range(0, 23)),
                        opt(environment::range(0, 59)),
                        opt(environment::range(0, 59)),
                        opt(environment::range(0, 999)),
                        opt(environment::range(0, 999)),
                        opt(environment::range(0, 999)),
                    ];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_PLAIN_TIME, {
                            t_3 = [
                                enum_(string_view::of(c"PlainTimeString")),
                                opt(options(string_view::of(c"TemporalOverflowOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_PLAIN_TIME),
                                environment::instance(js_type::TEMPORAL_PLAIN_TIME),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        rt::scoped!(vector<string_view, allocator<string_view>>, date_properties = vector::from_initializer_list(initializer_list::of(&[string_view::of(c"calendarId"), string_view::of(c"era"), string_view::of(c"eraYear"), string_view::of(c"year"), string_view::of(c"month"), string_view::of(c"monthCode"), string_view::of(c"day"), string_view::of(c"dayOfWeek"), string_view::of(c"dayOfYear"), string_view::of(c"weekOfYear"), string_view::of(c"yearOfWeek"), string_view::of(c"daysInWeek"), string_view::of(c"daysInMonth"), string_view::of(c"daysInYear"), string_view::of(c"monthsInYear"), string_view::of(c"inLeapYear")])));
        methods(
            js_type::TEMPORAL_PLAIN_DATE,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"toPlainYearMonth"),
                    js_type::TEMPORAL_PLAIN_YEAR_MONTH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toPlainMonthDay"),
                    js_type::TEMPORAL_PLAIN_MONTH_DAY,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalDateFields")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withCalendar"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"Calendar"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_DATE),
                            opt(options(string_view::of(c"TemporalDateDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_DATE),
                            opt(options(string_view::of(c"TemporalDateDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_DATE)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toPlainDateTime"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(environment::instance(js_type::TEMPORAL_PLAIN_TIME))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toZonedDateTime"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalToZonedOptions"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::new_copy(&raw const date_properties)).0,
        );
        {
            let mut t = rt::room!([ArgSpec; 4]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.PlainDate"),
                js_type::TEMPORAL_PLAIN_DATE,
                {
                    t = [
                        environment::range(1900, 2100),
                        environment::range(1, 12),
                        environment::range(1, 28),
                        opt(enum_(string_view::of(c"Calendar"))),
                    ];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_PLAIN_DATE, {
                            t_3 = [
                                enum_(string_view::of(c"PlainDateString")),
                                opt(options(string_view::of(c"TemporalOverflowOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_PLAIN_DATE),
                                environment::instance(js_type::TEMPORAL_PLAIN_DATE),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        rt::scoped!(vector<string_view, allocator<string_view>>, date_time_properties = vector::new_copy(&raw const date_properties));
        {
            rt::local!(t, [*const i8; 6]);
            *(t as *mut *const i8) = c"hour".as_ptr();
            *(t as *mut *const i8).add(1) = c"minute".as_ptr();
            *(t as *mut *const i8).add(2) = c"second".as_ptr();
            *(t as *mut *const i8).add(3) = c"millisecond".as_ptr();
            *(t as *mut *const i8).add(4) = c"microsecond".as_ptr();
            *(t as *mut *const i8).add(5) = c"nanosecond".as_ptr();
            let range = initializer_list::<*const i8>::of(t);
            for at_17 in rt::each(range.begin(), range.end()) {
                let p = string_view::from_value(*at_17);
                vector::push_back_copy(&raw mut date_time_properties, p);
            }
        }
        methods(
            js_type::TEMPORAL_PLAIN_DATE_TIME,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalDateTimeLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withPlainTime"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(environment::instance(js_type::TEMPORAL_PLAIN_TIME))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withCalendar"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"Calendar"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_DATE_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_PLAIN_DATE_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"round"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalRoundTo"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_DATE_TIME)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toZonedDateTime"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            enum_(string_view::of(c"TimeZone")),
                            opt(options(string_view::of(c"TemporalZonedOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toPlainDate"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toPlainTime"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::new_copy(&raw const date_time_properties)).0,
        );
        {
            let mut t = rt::room!([ArgSpec; 10]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.PlainDateTime"),
                js_type::TEMPORAL_PLAIN_DATE_TIME,
                {
                    t = [
                        environment::range(1900, 2100),
                        environment::range(1, 12),
                        environment::range(1, 28),
                        opt(environment::range(0, 23)),
                        opt(environment::range(0, 59)),
                        opt(environment::range(0, 59)),
                        opt(environment::range(0, 999)),
                        opt(environment::range(0, 999)),
                        opt(environment::range(0, 999)),
                        opt(enum_(string_view::of(c"Calendar"))),
                    ];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_PLAIN_DATE_TIME, {
                            t_3 = [
                                enum_(string_view::of(c"PlainDateTimeString")),
                                opt(options(string_view::of(c"TemporalOverflowOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_PLAIN_DATE_TIME),
                                environment::instance(js_type::TEMPORAL_PLAIN_DATE_TIME),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        methods(
            js_type::TEMPORAL_PLAIN_YEAR_MONTH,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_PLAIN_YEAR_MONTH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalYearMonthLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_PLAIN_YEAR_MONTH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalYearMonthDurationLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_PLAIN_YEAR_MONTH,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalYearMonthDurationLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_YEAR_MONTH)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_YEAR_MONTH)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_YEAR_MONTH)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toPlainDate"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalMonthDayLike"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"calendarId"),
                string_view::of(c"era"),
                string_view::of(c"eraYear"),
                string_view::of(c"year"),
                string_view::of(c"month"),
                string_view::of(c"monthCode"),
                string_view::of(c"daysInMonth"),
                string_view::of(c"daysInYear"),
                string_view::of(c"monthsInYear"),
                string_view::of(c"inLeapYear"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.PlainYearMonth"),
                js_type::TEMPORAL_PLAIN_YEAR_MONTH,
                {
                    t = [environment::range(1900, 2100), environment::range(1, 12)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_PLAIN_YEAR_MONTH, {
                            t_3 = [
                                enum_(string_view::of(c"PlainYearMonthString")),
                                opt(options(string_view::of(c"TemporalOverflowOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_PLAIN_YEAR_MONTH),
                                environment::instance(js_type::TEMPORAL_PLAIN_YEAR_MONTH),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        methods(
            js_type::TEMPORAL_PLAIN_MONTH_DAY,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_PLAIN_MONTH_DAY,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalMonthDayLike")),
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_PLAIN_MONTH_DAY)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toPlainDate"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalYearMonthLike"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"calendarId"),
                string_view::of(c"monthCode"),
                string_view::of(c"day"),
            ])))
            .0,
        );
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_7, BuiltinGlobal);
            constructor(
                t_7.p(),
                string_view::of(c"Temporal.PlainMonthDay"),
                js_type::TEMPORAL_PLAIN_MONTH_DAY,
                {
                    t = [environment::range(1, 12), environment::range(1, 28)];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_5 =
                        [sig(string_view::of(c"from"), js_type::TEMPORAL_PLAIN_MONTH_DAY, {
                            t_3 = [
                                enum_(string_view::of(c"PlainMonthDayString")),
                                opt(options(string_view::of(c"TemporalOverflowOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        })];
                    *t_6.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_5));
                    t_6.live()
                },
            );
            declare(t_7.live());
        }
        rt::scoped!(vector<string_view, allocator<string_view>>, zoned_properties = vector::new_copy(&raw const date_time_properties));
        {
            rt::local!(t, [*const i8; 6]);
            *(t as *mut *const i8) = c"timeZoneId".as_ptr();
            *(t as *mut *const i8).add(1) = c"epochMilliseconds".as_ptr();
            *(t as *mut *const i8).add(2) = c"epochNanoseconds".as_ptr();
            *(t as *mut *const i8).add(3) = c"offsetNanoseconds".as_ptr();
            *(t as *mut *const i8).add(4) = c"offset".as_ptr();
            *(t as *mut *const i8).add(5) = c"hoursInDay".as_ptr();
            let range = initializer_list::<*const i8>::of(t);
            for at_18 in rt::each(range.begin(), range.end()) {
                let p = string_view::from_value(*at_18);
                vector::push_back_copy(&raw mut zoned_properties, p);
            }
        }
        methods(
            js_type::TEMPORAL_ZONED_DATE_TIME,
            &mut rt::scoped(vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&[
                sig(
                    string_view::of(c"with"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            options(string_view::of(c"TemporalDateTimeLike")),
                            opt(options(string_view::of(c"TemporalZonedOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withPlainTime"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(environment::instance(js_type::TEMPORAL_PLAIN_TIME))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withCalendar"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"Calendar"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"withTimeZone"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"TimeZone"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"add"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"subtract"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            duration_like,
                            opt(options(string_view::of(c"TemporalOverflowOptions"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"until"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_ZONED_DATE_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"since"),
                    js_type::TEMPORAL_DURATION,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[
                            environment::instance(js_type::TEMPORAL_ZONED_DATE_TIME),
                            opt(options(string_view::of(c"TemporalDifference"))),
                        ]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"round"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[options(string_view::of(c"TemporalRoundTo"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"equals"),
                    js_type::BOOLEAN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[environment::instance(js_type::TEMPORAL_ZONED_DATE_TIME)]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"startOfDay"),
                    js_type::TEMPORAL_ZONED_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"getTimeZoneTransition"),
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[enum_(string_view::of(c"TemporalDirection"))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toInstant"),
                    js_type::TEMPORAL_INSTANT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toPlainDate"),
                    js_type::TEMPORAL_PLAIN_DATE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toPlainTime"),
                    js_type::TEMPORAL_PLAIN_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toPlainDateTime"),
                    js_type::TEMPORAL_PLAIN_DATE_TIME,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(options(string_view::of(c"TemporalZonedToString")))]),
                    ))
                    .0,
                ),
                sig(
                    string_view::of(c"toJSON"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
                sig(
                    string_view::of(c"toLocaleString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[opt(enum_(string_view::of(c"Locale")))]),
                    ))
                    .0,
                ),
            ])))
            .0,
            &mut rt::scoped(vector::new_copy(&raw const zoned_properties)).0,
        );
        {
            let mut t = rt::room!([ArgSpec; 3]);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_9, BuiltinGlobal);
            constructor(
                t_9.p(),
                string_view::of(c"Temporal.ZonedDateTime"),
                js_type::TEMPORAL_ZONED_DATE_TIME,
                {
                    t = [
                        of(js_type::BIGINT),
                        enum_(string_view::of(c"TimeZone")),
                        opt(enum_(string_view::of(c"Calendar"))),
                    ];
                    *t_2.p() =
                        vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                            ArgSpec,
                        >::of(
                            &raw const t
                        ));
                    t_2.live()
                },
                {
                    t_7 = [
                        sig(string_view::of(c"from"), js_type::TEMPORAL_ZONED_DATE_TIME, {
                            t_3 = [
                                enum_(string_view::of(c"ZonedDateTimeString")),
                                opt(options(string_view::of(c"TemporalZonedOptions"))),
                            ];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"compare"), js_type::NUMBER, {
                            t_5 = [
                                environment::instance(js_type::TEMPORAL_ZONED_DATE_TIME),
                                environment::instance(js_type::TEMPORAL_ZONED_DATE_TIME),
                            ];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                    ];
                    *t_8.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_7));
                    t_8.live()
                },
            );
            declare(t_9.live());
        }
        {
            rt::temp!(t, vector<ArgSpec, allocator<ArgSpec>>);
            rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, vector<ArgSpec, allocator<ArgSpec>>);
            let mut t_11 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_12, vector<BuiltinFunction, allocator<BuiltinFunction>>);
            rt::temp!(t_13, vector<string_view, allocator<string_view>>);
            rt::temp!(t_14, BuiltinGlobal);
            ns(
                t_14.p(),
                string_view::of(c"Temporal.Now"),
                {
                    t_11 = [
                        sig(string_view::of(c"instant"), js_type::TEMPORAL_INSTANT, {
                            *t.p() = vector::new();
                            t.live()
                        }),
                        sig(string_view::of(c"timeZoneId"), js_type::STRING, {
                            *t_2.p() = vector::new();
                            t_2.live()
                        }),
                        sig(string_view::of(c"plainDateISO"), js_type::TEMPORAL_PLAIN_DATE, {
                            t_3 = [opt(enum_(string_view::of(c"TimeZone")))];
                            *t_4.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_3),
                            );
                            t_4.live()
                        }),
                        sig(string_view::of(c"plainTimeISO"), js_type::TEMPORAL_PLAIN_TIME, {
                            t_5 = [opt(enum_(string_view::of(c"TimeZone")))];
                            *t_6.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_5),
                            );
                            t_6.live()
                        }),
                        sig(string_view::of(c"plainDateTimeISO"), js_type::TEMPORAL_PLAIN_DATE_TIME, {
                            t_7 = [opt(enum_(string_view::of(c"TimeZone")))];
                            *t_8.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_7),
                            );
                            t_8.live()
                        }),
                        sig(string_view::of(c"zonedDateTimeISO"), js_type::TEMPORAL_ZONED_DATE_TIME, {
                            t_9 = [opt(enum_(string_view::of(c"TimeZone")))];
                            *t_10.p() = vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                                initializer_list::<ArgSpec>::of(&raw const t_9),
                            );
                            t_10.live()
                        }),
                    ];
                    *t_12.p() = vector::from_initializer_list(initializer_list::<BuiltinFunction>::of(&raw const t_11));
                    t_12.live()
                },
                {
                    *t_13.p() = vector::new();
                    t_13.live()
                },
            );
            declare(t_14.live());
        }
        // --- Intl.Locale (row 13)
        // ---------------------------------------------------

        // Fuzzilli: jsIntlLocale and jsIntlLocaleConstructor.
        {
            rt::scoped!(vector<BuiltinFunction, allocator<BuiltinFunction>>, list = vector::<BuiltinFunction, allocator<BuiltinFunction>>::new());
            {
                rt::local!(t, [*const i8; 5]);
                *(t as *mut *const i8) = c"getCalendars".as_ptr();
                *(t as *mut *const i8).add(1) = c"getCollations".as_ptr();
                *(t as *mut *const i8).add(2) = c"getHourCycles".as_ptr();
                *(t as *mut *const i8).add(3) = c"getNumberingSystems".as_ptr();
                *(t as *mut *const i8).add(4) = c"getTimeZones".as_ptr();
                let range = initializer_list::<*const i8>::of(t);
                for name in rt::values(range.begin(), range.end()) {
                    vector::push_back_move_3(
                        &raw mut list,
                        &mut sig(
                            string_view::from_value(name),
                            js_type::ARRAY,
                            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                        ),
                    );
                }
            }
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"getTextInfo"),
                    js_type::OBJECT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"getWeekInfo"),
                    js_type::OBJECT,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"maximize"),
                    js_type::INTL_LOCALE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"minimize"),
                    js_type::INTL_LOCALE,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            );
            vector::push_back_move_3(
                &raw mut list,
                &mut sig(
                    string_view::of(c"toString"),
                    js_type::STRING,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::new()).0,
                ),
            );
            methods(
                js_type::INTL_LOCALE,
                &mut rt::scoped(vector::new_move(&raw mut list)).0,
                &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                    string_view::of(c"baseName"),
                    string_view::of(c"calendar"),
                    string_view::of(c"caseFirst"),
                    string_view::of(c"collation"),
                    string_view::of(c"hourCycle"),
                    string_view::of(c"language"),
                    string_view::of(c"numberingSystem"),
                    string_view::of(c"numeric"),
                    string_view::of(c"region"),
                    string_view::of(c"script"),
                    string_view::of(c"variants"),
                ])))
                .0,
            );
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, vector<ArgSpec, allocator<ArgSpec>>);
                rt::temp!(t_3, vector<BuiltinFunction, allocator<BuiltinFunction>>);
                rt::temp!(t_4, BuiltinGlobal);
                constructor(
                    t_4.p(),
                    string_view::of(c"Intl.Locale"),
                    js_type::INTL_LOCALE,
                    {
                        t = [enum_(string_view::of(c"Locale")), opt(options(string_view::of(c"IntlLocaleOptions")))];
                        *t_2.p() =
                            vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(initializer_list::<
                                ArgSpec,
                            >::of(
                                &raw const t
                            ));
                        t_2.live()
                    },
                    {
                        *t_3.p() = vector::new();
                        t_3.live()
                    },
                );
                declare(t_4.live());
            }
        }
        // --- d8 shell APIs (gap item 18): signatures for discovered paths ---------

        // d8-test.cc checks these arguments. Fuzzilli: V8CommonProfile.swift,
        // V8InterceptorObjectGenerator and V8AccessCheckedObjectGenerator.
        enums(
            string_view::of(c"AccessPolicy"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"same-context"),
                string_view::of(c"security-token"),
            ])))
            .0,
        );
        discovered(
            string_view::of(c"d8.test"),
            string_view::of(c"createInterceptorObject"),
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[callback(1)]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"d8.test"),
            string_view::of(c"createAccessCheckedObject"),
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[enum_(string_view::of(c"AccessPolicy"))]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"d8.test"),
            string_view::of(c"createAccessCheckedInterceptorObject"),
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[enum_(string_view::of(c"AccessPolicy")), callback(1)]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"d8.test"),
            string_view::of(c"setAccessPolicy"),
            false,
            js_type::NULLISH,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[of(js_type::OBJECT), enum_(string_view::of(c"AccessPolicy"))]),
            ))
            .0,
        );
        {
            let mut t = rt::room!([*const i8; 4]);
            *(&raw mut t as *mut *const i8) = c"createExternalizableString".as_ptr();
            *(&raw mut t as *mut *const i8).add(1) = c"createExternalizableTwoByteString".as_ptr();
            *(&raw mut t as *mut *const i8).add(2) = c"externalizeString".as_ptr();
            *(&raw mut t as *mut *const i8).add(3) = c"isOneByteString".as_ptr();
            let range = initializer_list::<*const i8>::of(&raw mut t);
            for name in rt::values(range.begin(), range.end()) {
                discovered(
                    string_view::from_value(name),
                    string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
                    false,
                    js_type::UNKNOWN,
                    &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                        initializer_list::of(&[of(js_type::STRING)]),
                    ))
                    .0,
                );
            }
        }
        // --- WebAssembly JS API objects (section (d), row 14) ---------------------

        // Fuzzilli: jsWebAssembly and its descriptors. The descriptors need some
        // keys, and the values follow the descriptor.
        enums(
            string_view::of(c"WasmTableElement"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"anyfunc"),
                string_view::of(c"externref"),
            ])))
            .0,
        );
        enums(
            string_view::of(c"WasmGlobalType"),
            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[
                string_view::of(c"i32"),
                string_view::of(c"f32"),
                string_view::of(c"f64"),
                string_view::of(c"externref"),
            ])))
            .0,
        );
        vector::push_back_move_5(
            &raw mut (*this).options,
            &mut rt::scoped(OptionsBag {
                name: string_view::of(c"WasmMemoryDescriptor"),
                keys: vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                    initializer_list::of(&[
                        OptionKey { key: string_view::of(c"initial"), value: environment::range(0, 2), required: true },
                        OptionKey {
                            key: string_view::of(c"maximum"),
                            value: environment::range(2, 8),
                            required: false,
                        },
                        OptionKey { key: string_view::of(c"shared"), value: of(js_type::BOOLEAN), required: false },
                    ]),
                ),
                min_keys: 0,
            })
            .0,
        );
        vector::push_back_move_5(
            &raw mut (*this).options,
            &mut rt::scoped(OptionsBag {
                name: string_view::of(c"WasmTableDescriptor"),
                keys: vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                    initializer_list::of(&[
                        OptionKey {
                            key: string_view::of(c"element"),
                            value: enum_(string_view::of(c"WasmTableElement")),
                            required: true,
                        },
                        OptionKey { key: string_view::of(c"initial"), value: environment::range(0, 4), required: true },
                        OptionKey {
                            key: string_view::of(c"maximum"),
                            value: environment::range(4, 8),
                            required: false,
                        },
                    ]),
                ),
                min_keys: 0,
            })
            .0,
        );
        vector::push_back_move_5(
            &raw mut (*this).options,
            &mut rt::scoped(OptionsBag {
                name: string_view::of(c"WasmGlobalDescriptor"),
                keys: vector::<OptionKey, allocator<OptionKey>>::from_initializer_list_option_key(
                    initializer_list::of(&[
                        OptionKey {
                            key: string_view::of(c"value"),
                            value: enum_(string_view::of(c"WasmGlobalType")),
                            required: true,
                        },
                        OptionKey { key: string_view::of(c"mutable"), value: of(js_type::BOOLEAN), required: false },
                    ]),
                ),
                min_keys: 0,
            })
            .0,
        );
        discovered(
            string_view::of(c"WebAssembly.Memory"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[options(string_view::of(c"WasmMemoryDescriptor"))]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"WebAssembly.Table"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[options(string_view::of(c"WasmTableDescriptor"))]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"WebAssembly.Global"),
            string_view { __data: rt::EMPTY.as_ptr(), __size: 0, _of: PhantomData },
            false,
            js_type::OBJECT,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[options(string_view::of(c"WasmGlobalDescriptor")), opt(of(js_type::NUMBER))]),
            ))
            .0,
        );
        discovered(
            string_view::of(c"WebAssembly"),
            string_view::of(c"validate"),
            false,
            js_type::BOOLEAN,
            &mut rt::scoped(vector::<ArgSpec, allocator<ArgSpec>>::from_initializer_list_arg_spec(
                initializer_list::of(&[environment::instance(js_type::TYPED_ARRAY)]),
            ))
            .0,
        );
    }
}

pub static ADD_TYPED_MODEL_GET: rt::Const<[*const i8; 11]> = rt::Const::new([
    c"getInt8".as_ptr(),
    c"getUint8".as_ptr(),
    c"getInt16".as_ptr(),
    c"getUint16".as_ptr(),
    c"getInt32".as_ptr(),
    c"getUint32".as_ptr(),
    c"getFloat16".as_ptr(),
    c"getFloat32".as_ptr(),
    c"getFloat64".as_ptr(),
    c"getBigInt64".as_ptr(),
    c"getBigUint64".as_ptr(),
]);

pub static ADD_TYPED_MODEL_SET: rt::Const<[*const i8; 11]> = rt::Const::new([
    c"setInt8".as_ptr(),
    c"setUint8".as_ptr(),
    c"setInt16".as_ptr(),
    c"setUint16".as_ptr(),
    c"setInt32".as_ptr(),
    c"setUint32".as_ptr(),
    c"setFloat16".as_ptr(),
    c"setFloat32".as_ptr(),
    c"setFloat64".as_ptr(),
    c"setBigInt64".as_ptr(),
    c"setBigUint64".as_ptr(),
]);

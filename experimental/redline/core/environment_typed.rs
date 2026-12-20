// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment_typed.cc

use crate::experimental::redline::copies::lib::vector::erase_if_builtin_function;
use crate::experimental::redline::core_::environment;
use crate::experimental::redline::core_::builder::{Call, JsType};
use crate::experimental::redline::core_::environment::{
    ArgKind, ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, DiscoveredSignatureEntry, EnumList, Environment,
    OptionKey, OptionsBag, any, callback, enum_, index, instance, int, iterable, length, of, opt, options, rest,
};
use crate::lib::algorithm::find_ptr___wrap_iter;
use crate::lib::deque::deque;
use crate::lib::initializer_list::{InitializerListStringView, initializer_list};
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::span::span;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{
    VectorArgSpec, VectorBuiltinFunction, VectorBuiltinGlobalAllocator, VectorBuiltinType,
    VectorDiscoveredSignatureEntry, VectorEnumList, VectorOptionKey, VectorOptionsBag, VectorStringViewAllocator,
};

/// The coarse hint of a typed parameter, for the code that reads
/// BuiltinFunction::args.
pub unsafe fn coarse_type(spec_: *const ArgSpec) -> JsType {
    match (*spec_).kind {
        ArgKind::Any => JsType::Unknown,
        ArgKind::Value | ArgKind::Instance => (*spec_).type_,
        ArgKind::Integer | ArgKind::Index | ArgKind::Length | ArgKind::Range => JsType::Number,
        ArgKind::Iterable => JsType::Array,
        ArgKind::Callback => JsType::Function,
        ArgKind::Options => JsType::Object,
        ArgKind::Enum => JsType::String,
    }
}

impl Environment {
    /// Keeps a parameter list alive as long as the environment.
    pub unsafe fn keep_params(this: *mut Self, params: *mut VectorArgSpec) -> span<ArgSpec, *const ArgSpec> {
        deque::<VectorArgSpec>::push_back_move_move::<21>(&raw mut (*this).owned_params, params);
        span::from_r_vector_ref(deque::<VectorArgSpec>::back::<21>(&raw mut (*this).owned_params))
    }

    /// The named string lists and options bags of typed parameters (ArgSpec
    /// kinds Enum and kOptions), or nullptr for an unknown name.
    pub unsafe fn enum_(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *const EnumList {
        for e in rt::each(
            VectorEnumList::begin_const(&raw const (*this).enums).__i,
            VectorEnumList::end_const(&raw const (*this).enums).__i,
        ) {
            if eq((*e).name, name) {
                return e;
            }
        }
        std::ptr::null::<EnumList>()
    }

    pub unsafe fn options(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *const OptionsBag {
        for o in rt::each(
            VectorOptionsBag::begin_const(&raw const (*this).options).__i,
            VectorOptionsBag::end_const(&raw const (*this).options).__i,
        ) {
            if eq((*o).name, name) {
                return o;
            }
        }
        std::ptr::null::<OptionsBag>()
    }

    /// The signature that the model knows for a discovered callable, or
    /// nullptr. `member` empty: the API itself (`new Path(...)` or
    /// `Path(...)`). Otherwise a static of `path`, or a prototype method if
    /// `prototype` is true. The DiscoveredApi generator uses it instead of the
    /// arity that the target reports.
    pub unsafe fn discovered_signature(
        this: *const Self,
        path: basic_string_view<i8, CharTraitsI8>,
        member: basic_string_view<i8, CharTraitsI8>,
        prototype: bool,
    ) -> *const BuiltinFunction {
        // Explicit entries, and the typed constructors of the model.
        for e in rt::each(
            VectorDiscoveredSignatureEntry::begin_const(&raw const (*this).discovered_signatures).__i,
            VectorDiscoveredSignatureEntry::end_const(&raw const (*this).discovered_signatures).__i,
        ) {
            if eq((*e).path, path) && eq((*e).member, member) && (*e).prototype == prototype {
                return &raw const (*e).function;
            }
        }
        let g: *const BuiltinGlobal =
            if member.empty() { std::ptr::null::<BuiltinGlobal>() } else { Self::global(this, path) };
        if g.is_null() {
            return std::ptr::null::<BuiltinFunction>();
        }
        if !prototype {
            for f in rt::each(
                VectorBuiltinFunction::begin_const(&raw const (*g).static_methods).__i,
                VectorBuiltinFunction::end_const(&raw const (*g).static_methods).__i,
            ) {
                if eq((*f).name, member) {
                    return f;
                }
            }
            return std::ptr::null::<BuiltinFunction>();
        }
        let bt = Self::for_type(this, (*g).instance_type);
        if !bt.is_null() {
            for f in rt::each(
                VectorBuiltinFunction::begin_const(&raw const (*bt).methods).__i,
                VectorBuiltinFunction::end_const(&raw const (*bt).methods).__i,
            ) {
                if eq((*f).name, member) {
                    return f;
                }
            }
        }
        std::ptr::null::<BuiltinFunction>()
    }

    /// Adds the typed part of the model (environment_typed.cc): parameter
    /// lists, enums, options bags and the types that the coarse tables lack.
    /// NOLINT(readability/fn_size)
    pub unsafe fn add_typed_model(this: *mut Self) {
        // --- helpers --------------------------------------------------------------

        // A typed signature. The arity and the coarse hints follow from the
        // parameter list.
        let mut sig = EnvironmentAddTypedModelClosure_2 { this_: this };
        let mut type_of = EnvironmentAddTypedModelClosure_3 { this_: this };
        // Adds methods to a type, or replaces the ones with the same name.
        let methods = EnvironmentAddTypedModelClosure_5 { type_of: &raw mut type_of };
        let mut global = EnvironmentAddTypedModelClosure_4 { this_: this };
        // Adds a constructor or a namespace, or completes an existing one: its
        // parameters and its statics (replaced by name). A typed constructor is
        // also the signature of its discovered path.
        let declare = EnvironmentAddTypedModelClosure_6 { this_: this, global: &raw mut global };
        // A constructible global with a typed constructor.
        let constructor = EnvironmentAddTypedModelClosure_7 { sig: &raw mut sig };
        // A namespace object with typed statics.
        let ns = EnvironmentAddTypedModelClosure_8 { _empty: 0 };
        let enums = EnvironmentAddTypedModelClosure_9 { this_: this };
        let bag = EnvironmentAddTypedModelClosure_10 { this_: this };
        // A signature for a discovered path outside the static model.
        let discovered = EnvironmentAddTypedModelClosure_11 { this_: this, sig: &raw mut sig };
        // --- enumerations and string formats --------------------------------------

        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 10]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalUnit".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"year".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"month".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"week".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"day".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"hour".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"minute".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"second".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"millisecond".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"microsecond".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"nanosecond".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDateUnit".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"year".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"month".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"week".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"day".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalTimeUnit".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"hour".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"minute".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"second".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"millisecond".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"microsecond".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"nanosecond".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 9]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalRoundingMode".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ceil".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"floor".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"expand".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"trunc".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"halfCeil".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"halfFloor".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"halfExpand".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"halfTrunc".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"halfEven".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 9,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalOverflow".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"constrain".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"reject".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDisambiguation".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"compatible".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"earlier".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"later".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"reject".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalOffset".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"prefer".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"use".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ignore".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"reject".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalShowCalendar".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"auto".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"always".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"never".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"critical".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalShowTimeZone".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"auto".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"never".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"critical".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalShowOffset".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"auto".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"never".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDirection".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"next".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"previous".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 16]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Calendar".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"iso8601".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"gregory".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"japanese".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"buddhist".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"chinese".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"coptic".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"dangi".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ethioaa".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ethiopic".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"hebrew".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"indian".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"islamic-civil".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"islamic-tbla".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"islamic-umalqura".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"persian".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"roc".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 16,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 11]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TimeZone".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"UTC".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Europe/Paris".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"America/New_York".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Asia/Tokyo".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Asia/Kolkata".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Australia/Lord_Howe".as_ptr(),
                                        __size: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Pacific/Apia".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"America/Sao_Paulo".as_ptr(),
                                        __size: 17,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"+05:30".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-08:00".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Etc/GMT+12".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 11,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 8]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainDateString".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2020-02-29".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-01-01".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-000001-12-31".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"+275760-09-13".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31[u-ca=hebrew]".as_ptr(),
                                        __size: 23,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30".as_ptr(),
                                        __size: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"20240131".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 8,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainTimeString".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"10:20:30".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"00:00".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"23:59:59.999999999".as_ptr(),
                                        __size: 18,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"T12:00".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"12:34:56.789".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainDateTimeString".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30".as_ptr(),
                                        __size: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-01-01T00:00".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2020-02-29T23:59:59.5".as_ptr(),
                                        __size: 21,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-03-10T02:30:00[u-ca=japanese]".as_ptr(),
                                        __size: 34,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainYearMonthString".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-12".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-02-29".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"+275760-09".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"PlainMonthDayString".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"01-31".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"--02-29".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"12-25".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-07-04".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"InstantString".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-01-01T00:00:00Z".as_ptr(),
                                        __size: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30.123Z".as_ptr(),
                                        __size: 24,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30+01:00".as_ptr(),
                                        __size: 25,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-271821-04-20T00:00Z".as_ptr(),
                                        __size: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2020-02-29T23:59:59.999999999Z".as_ptr(),
                                        __size: 30,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ZonedDateTimeString".as_ptr(),
                    __size: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30+01:00[Europe/Paris]".as_ptr(),
                                        __size: 39,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-01-01T00:00Z[UTC]".as_ptr(),
                                        __size: 22,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-03-31T03:30:00+02:00[Europe/Paris]".as_ptr(),
                                        __size: 39,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-11-03T01:30:00-04:00[America/New_York]".as_ptr(),
                                        __size: 43,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30[Asia/Tokyo][u-ca=japanese]".as_ptr(),
                                        __size: 46,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        // Days and smaller units only: a duration with years, months or weeks
        // needs a relativeTo option in compare, round and total.
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 8]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"DurationString".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"P1Y2M3DT4H5M6S".as_ptr(),
                                        __size: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"PT0S".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-P1D".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"PT1.5H".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"P3DT4H".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"PT36H".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"PT0.000000001S".as_ptr(),
                                        __size: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-PT2M30S".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 8,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 12]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Locale".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"en".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"en-US".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"de-DE".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ja-JP-u-ca-japanese".as_ptr(),
                                        __size: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ar-EG".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"zh-Hant-TW".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"fr-CA".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"he-IL".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"th-TH-u-nu-thai".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"und".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"sr-Latn-RS".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"tr".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 12,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LocaleLanguage".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"en".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"de".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ja".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"zh".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ar".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"tr".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LocaleScript".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Latn".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Cyrl".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Hant".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Arab".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LocaleRegion".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"US".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"DE".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"JP".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"419".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"BR".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LocaleHourCycle".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"h11".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"h12".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"h23".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"h24".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"LocaleCaseFirst".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"upper".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"lower".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"false".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"NumberingSystem".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"latn".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"arab".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"thai".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"hanidec".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"deva".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"beng".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 5]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Collation".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"standard".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"phonebk".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"pinyin".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"emoji".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"eor".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"NormalizationForm".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"NFC".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"NFD".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"NFKC".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"NFKD".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 10]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Base64String".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: rt::EMPTY.as_ptr(),
                                        __size: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"AA==".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"SGVsbG8=".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"SGVsbG8".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Zm9vYmFy".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"_-8".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"AQID".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"////".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"YWJj ZGVm".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"QQ".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"HexString".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: rt::EMPTY.as_ptr(),
                                        __size: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"00".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"deadbeef".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"0aFF".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"0123456789abcdef".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"ff00ff00ff00".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Base64Alphabet".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"base64".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"base64url".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Base64LastChunk".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"loose".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"strict".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"stop-before-partial".as_ptr(),
                                        __size: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"DateString".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-01-31T10:20:30Z".as_ptr(),
                                        __size: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Tue Mar 01 2022".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1970-01-01T00:00:00.000+01:00".as_ptr(),
                                        __size: 29,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"December 17, 1995 03:24:00".as_ptr(),
                                        __size: 26,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"2024-02-30".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"IteratorZipMode".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"shortest".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"longest".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"strict".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
            );
        }
        // --- options bags ---------------------------------------------------------

        // Fuzzilli: jsTemporalRoundTo, jsTemporalToStringSettings and the other
        // settings objects (JavaScriptEnvironment.swift, the OptionsBag section).
        {
            let mut t = rt::room!([OptionKey; 3]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalRoundTo".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"smallestUnit".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalTimeUnit".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingMode".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalRoundingMode".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingIncrement".as_ptr(),
                                            __size: 17,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 1),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 3]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDurationRound".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"largestUnit".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalTimeUnit".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"smallestUnit".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalTimeUnit".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingMode".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalRoundingMode".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 1]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDurationTotal".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [OptionKey {
                                    key: basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"unit".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"TemporalTimeUnit".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t
                            } as *const OptionKey,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDifference".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"largestUnit".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalTimeUnit".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingMode".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalRoundingMode".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDateDifference".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"largestUnit".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalDateUnit".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingMode".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalRoundingMode".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 3]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalToString".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"fractionalSecondDigits".as_ptr(),
                                            __size: 22,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 9),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"roundingMode".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalRoundingMode".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"calendarName".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalShowCalendar".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 4]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalZonedToString".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"fractionalSecondDigits".as_ptr(),
                                            __size: 22,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 9),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"calendarName".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalShowCalendar".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"timeZoneName".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalShowTimeZone".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"offset".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalShowOffset".as_ptr(),
                                            __size: 18,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 1]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalOverflowOptions".as_ptr(),
                    __size: 23,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [OptionKey {
                                    key: basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"overflow".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"TemporalOverflow".as_ptr(),
                                        __size: 16,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t
                            } as *const OptionKey,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 3]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalZonedOptions".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"disambiguation".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalDisambiguation".as_ptr(),
                                            __size: 22,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"offset".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalOffset".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"overflow".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TemporalOverflow".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 10]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDurationLike".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"years".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 3),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"months".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 14),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"weeks".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 5),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"days".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 40),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hours".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 30),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"minutes".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"seconds".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"milliseconds".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"microseconds".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"nanoseconds".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 1500),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 5]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalTimeDurationLike".as_ptr(),
                    __size: 24,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hours".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 30),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"minutes".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"seconds".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"milliseconds".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"nanoseconds".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 1500),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 4]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDateLike".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"year".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"day".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"calendar".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Calendar".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
                3,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 3]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDateFields".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"year".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"day".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 31),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 5]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalTimeLike".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hour".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"minute".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"second".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"millisecond".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 999),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"nanosecond".as_ptr(),
                                            __size: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 999),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 6]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalDateTimeLike".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"year".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"day".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hour".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"minute".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"second".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 59),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
                3,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalYearMonthLike".as_ptr(),
                    __size: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"year".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                2,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalYearMonthDurationLike".as_ptr(),
                    __size: 29,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"years".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 3),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"months".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 14),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalMonthDayLike".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"day".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 28),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                2,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 5]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalZonedLike".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"year".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"month".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"day".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hour".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: environment::range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"timeZone".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TimeZone".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 5,
                        },
                    );
                    t_2.live()
                },
                5,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"TemporalToZonedOptions".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"timeZone".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"TimeZone".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"plainTime".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"PlainTimeString".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 9]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"IntlLocaleOptions".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"language".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"LocaleLanguage".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"script".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"LocaleScript".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"region".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"LocaleRegion".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"calendar".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Calendar".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"collation".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Collation".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"hourCycle".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"LocaleHourCycle".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"caseFirst".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"LocaleCaseFirst".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"numeric".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: of(JsType::Boolean),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"numberingSystem".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"NumberingSystem".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 9,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ToBase64Options".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"alphabet".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Base64Alphabet".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"omitPadding".as_ptr(),
                                            __size: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: of(JsType::Boolean),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 2]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"FromBase64Options".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"alphabet".as_ptr(),
                                            __size: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Base64Alphabet".as_ptr(),
                                            __size: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"lastChunkHandling".as_ptr(),
                                            __size: 17,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Base64LastChunk".as_ptr(),
                                            __size: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t
                            } as *const OptionKey,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 1]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"BufferOptions".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [OptionKey {
                                    key: basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"maxByteLength".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: environment::range(64, 256),
                                    required: false,
                                }];
                                &raw const t
                            } as *const OptionKey,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                1,
            );
        }
        {
            let mut t = rt::room!([OptionKey; 1]);
            rt::temp!(t_2, VectorOptionKey);
            EnvironmentAddTypedModelClosure_10::call(
                &raw const bag,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"IteratorZipOptions".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorOptionKey::construct_from_initializer_list_option_key(
                        t_2.p(),
                        initializer_list::<OptionKey> {
                            __begin: {
                                t = [OptionKey {
                                    key: basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"mode".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"IteratorZipMode".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t
                            } as *const OptionKey,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                0,
            );
        }
        // --- DataView (gap report section (d), row 1)
        // -------------------------------

        // Fuzzilli: jsDataViews and jsDataViewConstructor. A new view starts at
        // byte 0 to 4 of a buffer of 16 bytes or more, so offsets 0 to 4 fit
        // every access.
        {
            rt::scoped!(VectorBuiltinFunction, list = VectorBuiltinFunction::new());
            for i in 0..size_of::<[*const i8; 11]>() / size_of::<*const i8>() {
                let big = i >= 9;
                let byte = i < 2;
                {
                    let mut t = rt::room!([ArgSpec; 1]);
                    let mut t_2 = rt::room!([ArgSpec; 2]);
                    rt::temp!(t_3, VectorArgSpec);
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(
                                *(ADD_TYPED_MODEL_GET.p() as *const *const i8).add(i),
                            ),
                            if big { JsType::BigInt } else { JsType::Number },
                            {
                                if byte {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [environment::range(0, 4)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                } else {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(0, 4), opt(of(JsType::Boolean))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                }
                                t_3.live()
                            },
                        ),
                    );
                }
                let value: ArgSpec = if big { of(JsType::BigInt) } else { of(JsType::Number) };
                {
                    let mut t = rt::room!([ArgSpec; 2]);
                    let mut t_2 = rt::room!([ArgSpec; 3]);
                    rt::temp!(t_3, VectorArgSpec);
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(
                                *(ADD_TYPED_MODEL_SET.p() as *const *const i8).add(i),
                            ),
                            JsType::Nullish,
                            {
                                if byte {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [environment::range(0, 4), value];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                } else {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(0, 4), value, opt(of(JsType::Boolean))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 3,
                                        },
                                    );
                                }
                                t_3.live()
                            },
                        ),
                    );
                }
            }
            {
                rt::temp!(t, VectorBuiltinFunction);
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
                rt::temp!(t_3, VectorStringViewAllocator);
                *t.p() = VectorBuiltinFunction::new_move(&raw mut list);
                EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::DataView, t.live(), {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"buffer".as_ptr(),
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
                                ];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 3,
                        },
                    );
                    t_3.live()
                });
            }
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, VectorArgSpec);
                rt::temp!(t_3, VectorBuiltinFunction);
                rt::temp!(t_4, BuiltinGlobal);
                EnvironmentAddTypedModelClosure_7::call(
                    t_4.p(),
                    &raw const constructor,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"DataView".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    JsType::DataView,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_2.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t = [instance(JsType::ArrayBuffer), opt(environment::range(0, 4))];
                                    &raw const t
                                } as *const ArgSpec,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    },
                    {
                        *t_3.p() = VectorBuiltinFunction::new();
                        t_3.live()
                    },
                );
                EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
            }
        }
        // --- ArrayBuffer and SharedArrayBuffer
        // --------------------------------------

        // Fuzzilli: jsArrayBuffers, jsSharedArrayBuffers. resize and grow need a
        // resizable buffer: the ResizableBuffer generators call them.
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_12, VectorBuiltinFunction);
            rt::temp!(t_13, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_12.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_11 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"slice".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::ArrayBuffer,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [opt(index()), opt(index())];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"transfer".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::ArrayBuffer,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [opt(length())];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"transferToFixedLength".as_ptr(),
                                    __size: 21,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::ArrayBuffer,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [opt(length())];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"sliceToImmutable".as_ptr(),
                                    __size: 16,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::ArrayBuffer,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [opt(index()), opt(index())];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"transferToImmutable".as_ptr(),
                                    __size: 19,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::ArrayBuffer,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [opt(length())];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                        ];
                        &raw const t_11
                    } as *const BuiltinFunction,
                    __size: 5,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::ArrayBuffer, t_12.live(), {
                *t_13.p() = VectorStringViewAllocator::new();
                t_13.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_4, VectorBuiltinFunction);
            let mut t_5 = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_6, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_4.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_3 = [EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"slice".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            JsType::SharedArrayBuffer,
                            {
                                VectorArgSpec::construct_from_initializer_list_arg_spec(
                                    t_2.p(),
                                    initializer_list::<ArgSpec> {
                                        __begin: {
                                            t = [opt(index()), opt(index())];
                                            &raw const t
                                        } as *const ArgSpec,
                                        __size: 2,
                                    },
                                );
                                t_2.live()
                            },
                        )];
                        &raw const t_3
                    } as *const BuiltinFunction,
                    __size: 1,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::SharedArrayBuffer, t_4.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_6.p(),
                    InitializerListStringView {
                        __begin: {
                            t_5 = [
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
                                    __data: c"growable".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_5
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 3,
                    },
                );
                t_6.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, VectorBuiltinFunction);
            rt::temp!(t_7, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_7.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"ArrayBuffer".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                JsType::ArrayBuffer,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    environment::range(16, 64),
                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"BufferOptions".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_5 = [EnvironmentAddTypedModelClosure_2::call(
                                    &raw const sig,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"isView".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    JsType::Boolean,
                                    {
                                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                                            t_4.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin: {
                                                    t_3 = [any()];
                                                    &raw const t_3
                                                }
                                                    as *const ArgSpec,
                                                __size: 1,
                                            },
                                        );
                                        t_4.live()
                                    },
                                )];
                                &raw const t_5
                            } as *const BuiltinFunction,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_7.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorBuiltinFunction);
            rt::temp!(t_4, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_4.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"SharedArrayBuffer".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                JsType::SharedArrayBuffer,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    environment::range(16, 64),
                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"BufferOptions".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_3.p() = VectorBuiltinFunction::new();
                    t_3.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
        }
        // --- Atomics (row 10)
        // -------------------------------------------------------

        // Fuzzilli: jsAtomicsObject. The array is a new Int32Array or a visible
        // typed array, so that most calls are valid.
        {
            rt::scoped!(VectorBuiltinFunction, list = VectorBuiltinFunction::new());
            {
                rt::local!(t, [*const i8; 7]);
                *(t as *mut *const i8) = c"add".as_ptr();
                *(t as *mut *const i8).add(1) = c"and".as_ptr();
                *(t as *mut *const i8).add(2) = c"exchange".as_ptr();
                *(t as *mut *const i8).add(3) = c"or".as_ptr();
                *(t as *mut *const i8).add(4) = c"store".as_ptr();
                *(t as *mut *const i8).add(5) = c"sub".as_ptr();
                *(t as *mut *const i8).add(6) = c"xor".as_ptr();
                let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 7 };
                for op in rt::values(range.begin(), range.end()) {
                    {
                        let mut t_2 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8>::from_s(op),
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [
                                                    instance(JsType::TypedArray),
                                                    environment::range(0, 3),
                                                    of(JsType::Number),
                                                ];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 3,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"load".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Number,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [instance(JsType::TypedArray), environment::range(0, 3)];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 2,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 4]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"compareExchange".as_ptr(),
                            __size: 15,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Number,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [
                                            instance(JsType::TypedArray),
                                            environment::range(0, 3),
                                            of(JsType::Number),
                                            of(JsType::Number),
                                        ];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 4,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"isLockFree".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Boolean,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [environment::range(1, 8)];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                rt::temp!(t, VectorBuiltinFunction);
                rt::temp!(t_2, VectorStringViewAllocator);
                rt::temp!(t_3, BuiltinGlobal);
                EnvironmentAddTypedModelClosure_8::call(
                    t_3.p(),
                    &raw const ns,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Atomics".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t.p() = VectorBuiltinFunction::new_move(&raw mut list);
                        t.live()
                    },
                    {
                        *t_2.p() = VectorStringViewAllocator::new();
                        t_2.live()
                    },
                );
                EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_3.live());
            }
        }
        // --- Map, Set and the weak collections (row 6) -----------------------------

        // Fuzzilli: jsMaps, jsSets, jsWeakMaps, jsWeakSets, jsWeakRefs and
        // jsFinalizationRegistrys.
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            rt::temp!(t_7, VectorArgSpec);
            rt::temp!(t_8, VectorArgSpec);
            rt::temp!(t_9, VectorArgSpec);
            let mut t_10 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_11, VectorBuiltinFunction);
            rt::temp!(t_12, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_11.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_10 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"forEach".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [callback(3), opt(any())];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"getOrInsert".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [any(), any()];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"getOrInsertComputed".as_ptr(),
                                    __size: 19,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [any(), callback(1)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"keys".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_7.p() = VectorArgSpec::new();
                                    t_7.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"values".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_8.p() = VectorArgSpec::new();
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"entries".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_9.p() = VectorArgSpec::new();
                                    t_9.live()
                                },
                            ),
                        ];
                        &raw const t_10
                    } as *const BuiltinFunction,
                    __size: 6,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::Map, t_11.live(), {
                *t_12.p() = VectorStringViewAllocator::new();
                t_12.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_16, VectorArgSpec);
            rt::temp!(t_17, VectorArgSpec);
            rt::temp!(t_18, VectorArgSpec);
            rt::temp!(t_19, VectorArgSpec);
            let mut t_20 = rt::room!([BuiltinFunction; 11]);
            rt::temp!(t_21, VectorBuiltinFunction);
            rt::temp!(t_22, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_21.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_20 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"union".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Set,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [instance(JsType::Set)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"intersection".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Set,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [instance(JsType::Set)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"difference".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Set,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [instance(JsType::Set)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"symmetricDifference".as_ptr(),
                                    __size: 19,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Set,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [instance(JsType::Set)];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"isSubsetOf".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [instance(JsType::Set)];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"isSupersetOf".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [instance(JsType::Set)];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"isDisjointFrom".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [instance(JsType::Set)];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"forEach".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [callback(3), opt(any())];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"keys".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_17.p() = VectorArgSpec::new();
                                    t_17.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"values".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_18.p() = VectorArgSpec::new();
                                    t_18.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"entries".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_19.p() = VectorArgSpec::new();
                                    t_19.live()
                                },
                            ),
                        ];
                        &raw const t_20
                    } as *const BuiltinFunction,
                    __size: 11,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::Set, t_21.live(), {
                *t_22.p() = VectorStringViewAllocator::new();
                t_22.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, VectorBuiltinFunction);
            rt::temp!(t_7, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_7.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Map".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                JsType::Map,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [opt(iterable(JsType::Array))];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_5 = [EnvironmentAddTypedModelClosure_2::call(
                                    &raw const sig,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"groupBy".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    JsType::Map,
                                    {
                                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                                            t_4.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin: {
                                                    t_3 = [iterable(JsType::Unknown), callback(2)];
                                                    &raw const t_3
                                                }
                                                    as *const ArgSpec,
                                                __size: 2,
                                            },
                                        );
                                        t_4.live()
                                    },
                                )];
                                &raw const t_5
                            } as *const BuiltinFunction,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_7.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorBuiltinFunction);
            rt::temp!(t_4, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_4.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Set".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
                JsType::Set,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [opt(iterable(JsType::Unknown))];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_3.p() = VectorBuiltinFunction::new();
                    t_3.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
        }
        // Keys of the weak collections are objects or non-registered symbols.
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_14, VectorBuiltinFunction);
            rt::temp!(t_15, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_14.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_13 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"get".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [of(JsType::Object)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"set".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::WeakMap,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [of(JsType::Object), any()];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"has".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [of(JsType::Object)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"delete".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [of(JsType::Object)];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"getOrInsert".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [of(JsType::Object), any()];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"getOrInsertComputed".as_ptr(),
                                    __size: 19,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [of(JsType::Object), callback(1)];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                        ];
                        &raw const t_13
                    } as *const BuiltinFunction,
                    __size: 6,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::WeakMap, t_14.live(), {
                *t_15.p() = VectorStringViewAllocator::new();
                t_15.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_8.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_7 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::WeakSet,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [of(JsType::Object)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"has".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [of(JsType::Object)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"delete".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [of(JsType::Object)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                        ];
                        &raw const t_7
                    } as *const BuiltinFunction,
                    __size: 3,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::WeakSet, t_8.live(), {
                *t_9.p() = VectorStringViewAllocator::new();
                t_9.live()
            });
        }
        {
            rt::temp!(t, VectorArgSpec);
            let mut t_2 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_3, VectorBuiltinFunction);
            rt::temp!(t_4, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_3.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_2 = [EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"deref".as_ptr(),
                                __size: 5,
                                _of: std::marker::PhantomData,
                            },
                            JsType::Unknown,
                            {
                                *t.p() = VectorArgSpec::new();
                                t.live()
                            },
                        )];
                        &raw const t_2
                    } as *const BuiltinFunction,
                    __size: 1,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::WeakRef, t_3.live(), {
                *t_4.p() = VectorStringViewAllocator::new();
                t_4.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 3]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_6, VectorBuiltinFunction);
            rt::temp!(t_7, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_6.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_5 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"register".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [of(JsType::Object), any(), opt(of(JsType::Object))];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 3,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"unregister".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [of(JsType::Object)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                        ];
                        &raw const t_5
                    } as *const BuiltinFunction,
                    __size: 2,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::FinalizationRegistry, t_6.live(), {
                *t_7.p() = VectorStringViewAllocator::new();
                t_7.live()
            });
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorBuiltinFunction);
            rt::temp!(t_3, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_3.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakMap".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                JsType::WeakMap,
                {
                    *t.p() = VectorArgSpec::new();
                    t.live()
                },
                {
                    *t_2.p() = VectorBuiltinFunction::new();
                    t_2.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_3.live());
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorBuiltinFunction);
            rt::temp!(t_3, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_3.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakSet".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                JsType::WeakSet,
                {
                    *t.p() = VectorArgSpec::new();
                    t.live()
                },
                {
                    *t_2.p() = VectorBuiltinFunction::new();
                    t_2.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_3.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorBuiltinFunction);
            rt::temp!(t_4, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_4.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WeakRef".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                JsType::WeakRef,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [of(JsType::Object)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_3.p() = VectorBuiltinFunction::new();
                    t_3.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorBuiltinFunction);
            rt::temp!(t_4, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_4.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"FinalizationRegistry".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                JsType::FinalizationRegistry,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [callback(1)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    *t_3.p() = VectorBuiltinFunction::new();
                    t_3.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
        }
        // --- Iterator helpers (row 4) ----------------------------------------------

        // Fuzzilli: jsIterator and jsIteratorConstructor. Iterator itself is
        // abstract: CodeGen makes iterators with Iterator.from or values().
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_16, VectorArgSpec);
            rt::temp!(t_17, VectorArgSpec);
            let mut t_18 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_19, VectorArgSpec);
            let mut t_20 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_21, VectorArgSpec);
            let mut t_22 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_23, VectorArgSpec);
            let mut t_24 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_25, VectorArgSpec);
            let mut t_26 = rt::room!([BuiltinFunction; 13]);
            rt::temp!(t_27, VectorBuiltinFunction);
            let mut t_28 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_29, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_27.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_26 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"next".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Object,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [opt(any())];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"return".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Object,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [opt(any())];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"map".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [callback(2)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"filter".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [callback(2)];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"take".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [length()];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"drop".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [length()];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"flatMap".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [callback(2)];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"reduce".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [callback(3), opt(any())];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toArray".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Array,
                                {
                                    *t_17.p() = VectorArgSpec::new();
                                    t_17.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"forEach".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_19.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_18 = [callback(2)];
                                                &raw const t_18
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_19.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"some".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_21.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_20 = [callback(2)];
                                                &raw const t_20
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_21.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"every".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_23.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_22 = [callback(2)];
                                                &raw const t_22
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_23.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"find".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_25.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_24 = [callback(2)];
                                                &raw const t_24
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_25.live()
                                },
                            ),
                        ];
                        &raw const t_26
                    } as *const BuiltinFunction,
                    __size: 13,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::Iterator, t_27.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_29.p(),
                    InitializerListStringView {
                        __begin: {
                            t_28 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"done".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"value".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_28
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 2,
                    },
                );
                t_29.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            rt::temp!(t_7, BuiltinGlobal);
            let v = t_7.p();
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Iterator".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            };
            (*v).type_ = JsType::Class;
            (*v).constructible = false;
            (*v).instance_type = JsType::Iterator;
            (*v).min_args = 0;
            (*v).max_args = 0;
            let mut t_8: [BuiltinFunction; 3] = [
                EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"from".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Iterator,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_2.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t = [iterable(JsType::Unknown)];
                                    &raw const t
                                } as *const ArgSpec,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                ),
                EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"concat".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Iterator,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_4.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t_3 = [iterable(JsType::Unknown), rest(iterable(JsType::Unknown))];
                                    &raw const t_3
                                } as *const ArgSpec,
                                __size: 2,
                            },
                        );
                        t_4.live()
                    },
                ),
                EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"zip".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Iterator,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_6.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t_5 = [
                                        iterable(JsType::Array),
                                        opt(options(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"IteratorZipOptions".as_ptr(),
                                            __size: 18,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t_5
                                } as *const ArgSpec,
                                __size: 2,
                            },
                        );
                        t_6.live()
                    },
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_8 as *const BuiltinFunction, __size: 3 },
            );
            let mut t_9: [basic_string_view<i8, CharTraitsI8>; 1] = [basic_string_view::<i8, CharTraitsI8> {
                __data: c"prototype".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            }];
            VectorStringViewAllocator::construct_from_initializer_list(
                &raw mut (*v).static_properties,
                InitializerListStringView {
                    __begin: &raw const t_9 as *const basic_string_view<i8, CharTraitsI8>,
                    __size: 1,
                },
            );
            (*v).params = span::<ArgSpec, *const ArgSpec>::new();
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_7.live());
        }
        // Typed arrays, arrays and strings return iterators too.
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorArgSpec);
            let mut t_4 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_5, VectorBuiltinFunction);
            rt::temp!(t_6, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_4 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"keys".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t.p() = VectorArgSpec::new();
                                    t.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"values".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_2.p() = VectorArgSpec::new();
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"entries".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_3.p() = VectorArgSpec::new();
                                    t_3.live()
                                },
                            ),
                        ];
                        &raw const t_4
                    } as *const BuiltinFunction,
                    __size: 3,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::Array, t_5.live(), {
                *t_6.p() = VectorStringViewAllocator::new();
                t_6.live()
            });
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorArgSpec);
            let mut t_4 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_5, VectorBuiltinFunction);
            rt::temp!(t_6, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_5.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_4 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"keys".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t.p() = VectorArgSpec::new();
                                    t.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"values".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_2.p() = VectorArgSpec::new();
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"entries".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Iterator,
                                {
                                    *t_3.p() = VectorArgSpec::new();
                                    t_3.live()
                                },
                            ),
                        ];
                        &raw const t_4
                    } as *const BuiltinFunction,
                    __size: 3,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TypedArray, t_5.live(), {
                *t_6.p() = VectorStringViewAllocator::new();
                t_6.live()
            });
        }
        // --- DisposableStack and AsyncDisposableStack (row 8) ----------------------

        // Fuzzilli: jsDisposableStacks and jsAsyncDisposableStacks. use() needs a
        // disposable or null: a null or undefined value is always valid.
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            rt::temp!(t_7, VectorArgSpec);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_10, VectorBuiltinFunction);
            let mut t_11 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_12, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_10.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_9 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"use".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [of(JsType::Nullish)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"adopt".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [any(), callback(1)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"defer".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [callback(0)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"move".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::DisposableStack,
                                {
                                    *t_7.p() = VectorArgSpec::new();
                                    t_7.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"dispose".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    *t_8.p() = VectorArgSpec::new();
                                    t_8.live()
                                },
                            ),
                        ];
                        &raw const t_9
                    } as *const BuiltinFunction,
                    __size: 5,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::DisposableStack, t_10.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_12.p(),
                    InitializerListStringView {
                        __begin: {
                            t_11 = [basic_string_view::<i8, CharTraitsI8> {
                                __data: c"disposed".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            }];
                            &raw const t_11
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 1,
                    },
                );
                t_12.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            rt::temp!(t_7, VectorArgSpec);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_10, VectorBuiltinFunction);
            let mut t_11 = rt::room!([basic_string_view<i8, CharTraitsI8>; 1]);
            rt::temp!(t_12, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_10.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_9 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"use".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [of(JsType::Nullish)];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"adopt".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [any(), callback(1)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"defer".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Nullish,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [callback(0)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"move".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::AsyncDisposableStack,
                                {
                                    *t_7.p() = VectorArgSpec::new();
                                    t_7.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"disposeAsync".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Promise,
                                {
                                    *t_8.p() = VectorArgSpec::new();
                                    t_8.live()
                                },
                            ),
                        ];
                        &raw const t_9
                    } as *const BuiltinFunction,
                    __size: 5,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::AsyncDisposableStack, t_10.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_12.p(),
                    InitializerListStringView {
                        __begin: {
                            t_11 = [basic_string_view::<i8, CharTraitsI8> {
                                __data: c"disposed".as_ptr(),
                                __size: 8,
                                _of: std::marker::PhantomData,
                            }];
                            &raw const t_11
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 1,
                    },
                );
                t_12.live()
            });
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorBuiltinFunction);
            rt::temp!(t_3, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_3.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"DisposableStack".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                JsType::DisposableStack,
                {
                    *t.p() = VectorArgSpec::new();
                    t.live()
                },
                {
                    *t_2.p() = VectorBuiltinFunction::new();
                    t_2.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_3.live());
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorBuiltinFunction);
            rt::temp!(t_3, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_3.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"AsyncDisposableStack".as_ptr(),
                    __size: 20,
                    _of: std::marker::PhantomData,
                },
                JsType::AsyncDisposableStack,
                {
                    *t.p() = VectorArgSpec::new();
                    t.live()
                },
                {
                    *t_2.p() = VectorBuiltinFunction::new();
                    t_2.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_3.live());
        }
        // --- Date (row 5)
        // -----------------------------------------------------------

        // Fuzzilli: jsDate and jsDateConstructor.
        {
            rt::scoped!(VectorBuiltinFunction, list = VectorBuiltinFunction::new());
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
                let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 20 };
                for getter in rt::values(range.begin(), range.end()) {
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(getter),
                            JsType::Number,
                            &mut rt::scoped(VectorArgSpec::new()).0,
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
                let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 6 };
                for to in rt::values(range.begin(), range.end()) {
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(to),
                            JsType::String,
                            &mut rt::scoped(VectorArgSpec::new()).0,
                        ),
                    );
                }
            }
            {
                let mut t = rt::room!([*const i8; 3]);
                *(&raw mut t as *mut *const i8) = c"toLocaleString".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"toLocaleDateString".as_ptr();
                *(&raw mut t as *mut *const i8).add(2) = c"toLocaleTimeString".as_ptr();
                let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 3 };
                for to in rt::values(range.begin(), range.end()) {
                    {
                        let mut t_2 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8>::from_s(to),
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"setTime".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Number,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [int()];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([*const i8; 2]);
                *(&raw mut t as *mut *const i8) = c"set".as_ptr();
                *(&raw mut t as *mut *const i8).add(1) = c"setUTC".as_ptr();
                let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 2 };
                for prefix in rt::values(range.begin(), range.end()) {
                    let p = basic_string_view::<i8, CharTraitsI8>::from_s(prefix);
                    let utc = p.size() > 3;
                    {
                        let mut t_2 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCMilliseconds".as_ptr(),
                                        __size: 18,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setMilliseconds".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(0, 999)];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 2]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCSeconds".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setSeconds".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(0, 59), opt(environment::range(0, 999))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCMinutes".as_ptr(),
                                        __size: 13,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setMinutes".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [
                                                    environment::range(0, 59),
                                                    opt(environment::range(0, 59)),
                                                    opt(environment::range(0, 999)),
                                                ];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 3,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 4]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCHours".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setHours".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [
                                                    environment::range(0, 23),
                                                    opt(environment::range(0, 59)),
                                                    opt(environment::range(0, 59)),
                                                    opt(environment::range(0, 999)),
                                                ];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 4,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCDate".as_ptr(),
                                        __size: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setDate".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(1, 31)];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 2]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCMonth".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setMonth".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [environment::range(0, 11), opt(environment::range(1, 31))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_2 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setUTCFullYear".as_ptr(),
                                        __size: 14,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"setFullYear".as_ptr(),
                                        __size: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [
                                                    environment::range(1900, 2100),
                                                    opt(environment::range(0, 11)),
                                                    opt(environment::range(1, 31)),
                                                ];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 3,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"setYear".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Number,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [environment::range(0, 199)];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            EnvironmentAddTypedModelClosure_5::call(
                &raw const methods,
                JsType::Date,
                &mut rt::scoped(VectorBuiltinFunction::new_move(&raw mut list)).0,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
            );
            {
                let mut t = rt::room!([ArgSpec; 7]);
                rt::temp!(t_2, VectorArgSpec);
                rt::temp!(t_3, VectorArgSpec);
                let mut t_4 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_5, VectorArgSpec);
                let mut t_6 = rt::room!([ArgSpec; 7]);
                rt::temp!(t_7, VectorArgSpec);
                let mut t_8 = rt::room!([BuiltinFunction; 3]);
                rt::temp!(t_9, VectorBuiltinFunction);
                rt::temp!(t_10, BuiltinGlobal);
                EnvironmentAddTypedModelClosure_7::call(
                    t_10.p(),
                    &raw const constructor,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Date".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Date,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_2.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t = [
                                        opt(environment::range(1900, 2100)),
                                        opt(environment::range(0, 11)),
                                        opt(environment::range(1, 31)),
                                        opt(environment::range(0, 23)),
                                        opt(environment::range(0, 59)),
                                        opt(environment::range(0, 59)),
                                        opt(environment::range(0, 999)),
                                    ];
                                    &raw const t
                                } as *const ArgSpec,
                                __size: 7,
                            },
                        );
                        t_2.live()
                    },
                    {
                        VectorBuiltinFunction::construct_from_initializer_list(
                            t_9.p(),
                            initializer_list::<BuiltinFunction> {
                                __begin: {
                                    t_8 = [
                                        EnvironmentAddTypedModelClosure_2::call(
                                            &raw const sig,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"now".as_ptr(),
                                                __size: 3,
                                                _of: std::marker::PhantomData,
                                            },
                                            JsType::Number,
                                            {
                                                *t_3.p() = VectorArgSpec::new();
                                                t_3.live()
                                            },
                                        ),
                                        EnvironmentAddTypedModelClosure_2::call(
                                            &raw const sig,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"parse".as_ptr(),
                                                __size: 5,
                                                _of: std::marker::PhantomData,
                                            },
                                            JsType::Number,
                                            {
                                                VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                    t_5.p(),
                                                    initializer_list::<ArgSpec> {
                                                        __begin: {
                                                            t_4 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"DateString".as_ptr(),
                                                                __size: 10,
                                                                _of: std::marker::PhantomData,
                                                            })];
                                                            &raw const t_4
                                                        }
                                                            as *const ArgSpec,
                                                        __size: 1,
                                                    },
                                                );
                                                t_5.live()
                                            },
                                        ),
                                        EnvironmentAddTypedModelClosure_2::call(
                                            &raw const sig,
                                            basic_string_view::<i8, CharTraitsI8> {
                                                __data: c"UTC".as_ptr(),
                                                __size: 3,
                                                _of: std::marker::PhantomData,
                                            },
                                            JsType::Number,
                                            {
                                                VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                    t_7.p(),
                                                    initializer_list::<ArgSpec> {
                                                        __begin: {
                                                            t_6 = [
                                                                environment::range(1900, 2100),
                                                                opt(environment::range(0, 11)),
                                                                opt(environment::range(1, 31)),
                                                                opt(environment::range(0, 23)),
                                                                opt(environment::range(0, 59)),
                                                                opt(environment::range(0, 59)),
                                                                opt(environment::range(0, 999)),
                                                            ];
                                                            &raw const t_6
                                                        }
                                                            as *const ArgSpec,
                                                        __size: 7,
                                                    },
                                                );
                                                t_7.live()
                                            },
                                        ),
                                    ];
                                    &raw const t_8
                                } as *const BuiltinFunction,
                                __size: 3,
                            },
                        );
                        t_9.live()
                    },
                );
                EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_10.live());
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
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            rt::temp!(t_13, VectorArgSpec);
            let mut t_14 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_15, VectorArgSpec);
            let mut t_16 = rt::room!([BuiltinFunction; 7]);
            rt::temp!(t_17, VectorBuiltinFunction);
            rt::temp!(t_18, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_18.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Promise".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                JsType::Promise,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [callback(2)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_17.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_16 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"resolve".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [opt(any())];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"all".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [iterable(JsType::Promise)];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"allSettled".as_ptr(),
                                            __size: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_8.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_7 = [iterable(JsType::Promise)];
                                                        &raw const t_7
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_8.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"any".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_10.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_9 = [iterable(JsType::Promise)];
                                                        &raw const t_9
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_10.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"race".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_12.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_11 = [iterable(JsType::Promise)];
                                                        &raw const t_11
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_12.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"withResolvers".as_ptr(),
                                            __size: 13,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Object,
                                        {
                                            *t_13.p() = VectorArgSpec::new();
                                            t_13.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"try".as_ptr(),
                                            __size: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Promise,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_15.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_14 = [callback(1), rest(any())];
                                                        &raw const t_14
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_15.live()
                                        },
                                    ),
                                ];
                                &raw const t_16
                            } as *const BuiltinFunction,
                            __size: 7,
                        },
                    );
                    t_17.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_18.live());
        }
        let promise = EnvironmentAddTypedModelClosure_4::call(
            &raw const global,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Promise".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        );
        if !promise.is_null() {
            erase_if_builtin_function(
                &raw mut (*promise).static_methods,
                EnvironmentAddTypedModelClosure { _empty: 0 },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_8.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_7 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"then".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Promise,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [callback(1), opt(callback(1))];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"catch".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Promise,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [callback(1)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"finally".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Promise,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [callback(0)];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                        ];
                        &raw const t_7
                    } as *const BuiltinFunction,
                    __size: 3,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::Promise, t_8.live(), {
                *t_9.p() = VectorStringViewAllocator::new();
                t_9.live()
            });
        }
        // --- JSON, BigInt, Proxy and the typed array constructors -----------------

        // Fuzzilli: jsJSONObject, jsBigIntConstructor, jsProxyConstructor and
        // jsTypedArrayConstructor. The JSON texts are valid, so parse() succeeds.
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 8]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"JsonText".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"{}".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"[]".as_ptr(),
                                        __size: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"[1,2,3]".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"{\"a\":1,\"b\":[true,null]}".as_ptr(),
                                        __size: 23,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"\"str\"".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1e3".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"null".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"{\"__proto__\":{\"x\":1}}".as_ptr(),
                                        __size: 21,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 8,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"JsonPrimitive".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"1".as_ptr(),
                                        __size: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"-0.5".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"\"s\"".as_ptr(),
                                        __size: 3,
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
                                        __data: c"1e400".as_ptr(),
                                        __size: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 3]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_10, VectorBuiltinFunction);
            rt::temp!(t_11, VectorStringViewAllocator);
            rt::temp!(t_12, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_8::call(
                t_12.p(),
                &raw const ns,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"JSON".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_10.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_9 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"parse".as_ptr(),
                                            __size: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Unknown,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_2.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"JsonText".as_ptr(),
                                                                __size: 8,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(callback(2)),
                                                        ];
                                                        &raw const t
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_2.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"stringify".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::String,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [any(), opt(callback(2)), opt(environment::range(0, 4))];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 3,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"rawJSON".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Object,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"JsonPrimitive".as_ptr(),
                                                            __size: 13,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"isRawJSON".as_ptr(),
                                            __size: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Boolean,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_8.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_7 = [any()];
                                                        &raw const t_7
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_8.live()
                                        },
                                    ),
                                ];
                                &raw const t_9
                            } as *const BuiltinFunction,
                            __size: 4,
                        },
                    );
                    t_10.live()
                },
                {
                    *t_11.p() = VectorStringViewAllocator::new();
                    t_11.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_12.live());
        }
        let bigint = EnvironmentAddTypedModelClosure_4::call(
            &raw const global,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"BigInt".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        );
        if !bigint.is_null() {
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorArgSpec::construct_from_initializer_list_arg_spec(
                    t_2.p(),
                    initializer_list::<ArgSpec> {
                        __begin: {
                            t = [int()];
                            &raw const t
                        } as *const ArgSpec,
                        __size: 1,
                    },
                );
                (*bigint).params = Self::keep_params(this, t_2.live());
            }
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, VectorBuiltinFunction);
            rt::temp!(t_7, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_7.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Proxy".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [of(JsType::Object), of(JsType::Object)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_5 = [EnvironmentAddTypedModelClosure_2::call(
                                    &raw const sig,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"revocable".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    JsType::Object,
                                    {
                                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                                            t_4.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin: {
                                                    t_3 = [of(JsType::Object), of(JsType::Object)];
                                                    &raw const t_3
                                                }
                                                    as *const ArgSpec,
                                                __size: 2,
                                            },
                                        );
                                        t_4.live()
                                    },
                                )];
                                &raw const t_5
                            } as *const BuiltinFunction,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_7.live());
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
            let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 12 };
            for name in rt::values(range.begin(), range.end()) {
                {
                    let mut t_2 = rt::room!([ArgSpec; 1]);
                    rt::temp!(t_3, VectorArgSpec);
                    rt::temp!(t_4, VectorBuiltinFunction);
                    rt::temp!(t_5, BuiltinGlobal);
                    EnvironmentAddTypedModelClosure_7::call(
                        t_5.p(),
                        &raw const constructor,
                        basic_string_view::<i8, CharTraitsI8>::from_s(name),
                        JsType::TypedArray,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_3.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t_2 = [opt(length())];
                                        &raw const t_2
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                        {
                            *t_4.p() = VectorBuiltinFunction::new();
                            t_4.live()
                        },
                    );
                    EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_5.live());
                }
            }
        }
        // --- Uint8Array base64 and hex (row 7) -------------------------------------

        // Fuzzilli: jsTypedArrayConstructor("Uint8Array") and the extra methods
        // of jsTypedArrays("Uint8Array"). Only Uint8Array has them, so the
        // methods are signatures for discovered paths, not methods of the coarse
        // typed array type.
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            rt::temp!(t_5, BuiltinGlobal);
            let v = t_5.p();
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"Uint8Array".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            };
            (*v).type_ = JsType::Class;
            (*v).constructible = true;
            (*v).instance_type = JsType::TypedArray;
            (*v).min_args = 0;
            (*v).max_args = 3;
            let mut t_6: [BuiltinFunction; 2] = [
                EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fromBase64".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData,
                    },
                    JsType::TypedArray,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_2.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t = [
                                        enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Base64String".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        opt(options(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"FromBase64Options".as_ptr(),
                                            __size: 17,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t
                                } as *const ArgSpec,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    },
                ),
                EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"fromHex".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    JsType::TypedArray,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_4.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t_3 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"HexString".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    })];
                                    &raw const t_3
                                } as *const ArgSpec,
                                __size: 1,
                            },
                        );
                        t_4.live()
                    },
                ),
            ];
            VectorBuiltinFunction::construct_from_initializer_list(
                &raw mut (*v).static_methods,
                initializer_list::<BuiltinFunction> { __begin: &raw const t_6 as *const BuiltinFunction, __size: 2 },
            );
            (*v).static_properties = VectorStringViewAllocator::new();
            (*v).params = span::<ArgSpec, *const ArgSpec>::new();
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_5.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint8Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"toBase64".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                true,
                JsType::String,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"ToBase64Options".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                }))];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        EnvironmentAddTypedModelClosure_11::call(
            &raw const discovered,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"Uint8Array".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"toHex".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            true,
            JsType::String,
            &mut rt::scoped(VectorArgSpec::new()).0,
        );
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint8Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"setFromBase64".as_ptr(),
                    __size: 13,
                    _of: std::marker::PhantomData,
                },
                true,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Base64String".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"FromBase64Options".as_ptr(),
                                        __size: 17,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Uint8Array".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"setFromHex".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
                true,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"HexString".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        // --- String: Annex B and the other methods (section (d), String row) ------

        // Fuzzilli: jsString. The Annex B methods wrap the string in HTML tags.
        {
            rt::scoped!(VectorBuiltinFunction, list = VectorBuiltinFunction::new());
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
                let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 14 };
                for name in rt::values(range.begin(), range.end()) {
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(name),
                            JsType::String,
                            &mut rt::scoped(VectorArgSpec::new()).0,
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
                let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 4 };
                for name in rt::values(range.begin(), range.end()) {
                    {
                        let mut t_2 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_3, VectorArgSpec);
                        VectorBuiltinFunction::push_back_move_move_2(
                            &raw mut list,
                            &mut EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8>::from_s(name),
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_3.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_2 = [opt(of(JsType::String))];
                                                &raw const t_2
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"lastIndexOf".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Number,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [of(JsType::String), opt(index())];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 2,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"toLocaleLowerCase".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        JsType::String,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Locale".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"toLocaleUpperCase".as_ptr(),
                            __size: 17,
                            _of: std::marker::PhantomData,
                        },
                        JsType::String,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Locale".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"normalize".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                        JsType::String,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"NormalizationForm".as_ptr(),
                                            __size: 17,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            {
                let mut t = rt::room!([ArgSpec; 1]);
                rt::temp!(t_2, VectorArgSpec);
                VectorBuiltinFunction::push_back_move_move_2(
                    &raw mut list,
                    &mut EnvironmentAddTypedModelClosure_2::call(
                        &raw const sig,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"matchAll".as_ptr(),
                            __size: 8,
                            _of: std::marker::PhantomData,
                        },
                        JsType::Iterator,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_2.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t = [of(JsType::RegExp)];
                                        &raw const t
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                    ),
                );
            }
            EnvironmentAddTypedModelClosure_5::call(
                &raw const methods,
                JsType::String,
                &mut rt::scoped(VectorBuiltinFunction::new_move(&raw mut list)).0,
                &mut rt::scoped(VectorStringViewAllocator::new()).0,
            );
        }
        // --- Temporal (row 3)
        // -------------------------------------------------------

        // Fuzzilli: jsTemporalObject, jsTemporalNow and the 8 Temporal types with
        // their constructors. The arguments stay in range: a constructor gets
        // valid fields, from() gets a valid string or property bag.
        let duration_like = options(basic_string_view::<i8, CharTraitsI8> {
            __data: c"TemporalDurationLike".as_ptr(),
            __size: 20,
            _of: std::marker::PhantomData,
        });
        let time_duration_like = options(basic_string_view::<i8, CharTraitsI8> {
            __data: c"TemporalTimeDurationLike".as_ptr(),
            __size: 24,
            _of: std::marker::PhantomData,
        });
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            rt::temp!(t_3, VectorArgSpec);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            rt::temp!(t_15, VectorArgSpec);
            let mut t_16 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_17, VectorArgSpec);
            let mut t_18 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_19, VectorBuiltinFunction);
            let mut t_20 = rt::room!([basic_string_view<i8, CharTraitsI8>; 12]);
            rt::temp!(t_21, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_19.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_18 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [duration_like];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"negated".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    *t_3.p() = VectorArgSpec::new();
                                    t_3.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"abs".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    *t_4.p() = VectorArgSpec::new();
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [time_duration_like];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [time_duration_like];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"round".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalDurationRound".as_ptr(),
                                                    __size: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"total".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Number,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalDurationTotal".as_ptr(),
                                                    __size: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_15.p() = VectorArgSpec::new();
                                    t_15.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_17.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_16 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_16
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_17.live()
                                },
                            ),
                        ];
                        &raw const t_18
                    } as *const BuiltinFunction,
                    __size: 10,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalDuration, t_19.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_21.p(),
                    InitializerListStringView {
                        __begin: {
                            t_20 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"years".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"months".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"weeks".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"days".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"hours".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"minutes".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"seconds".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"milliseconds".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"microseconds".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"nanoseconds".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"sign".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"blank".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_20
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 12,
                    },
                );
                t_21.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 10]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.Duration".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalDuration,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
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
                                &raw const t
                            } as *const ArgSpec,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalDuration,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"DurationString".as_ptr(),
                                                            __size: 14,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalDuration),
                                                            instance(JsType::TemporalDuration),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            rt::temp!(t_15, VectorArgSpec);
            let mut t_16 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_17, VectorArgSpec);
            let mut t_18 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_19, VectorArgSpec);
            let mut t_20 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_21, VectorBuiltinFunction);
            let mut t_22 = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_23, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_21.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_20 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalInstant,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [time_duration_like];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalInstant,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [time_duration_like];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [
                                                    instance(JsType::TemporalInstant),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [
                                                    instance(JsType::TemporalInstant),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"round".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalInstant,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalRoundTo".as_ptr(),
                                                    __size: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [instance(JsType::TemporalInstant)];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_15.p() = VectorArgSpec::new();
                                    t_15.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_17.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_16 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_16
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_17.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toZonedDateTimeISO".as_ptr(),
                                    __size: 18,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_19.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_18 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TimeZone".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_18
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_19.live()
                                },
                            ),
                        ];
                        &raw const t_20
                    } as *const BuiltinFunction,
                    __size: 10,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalInstant, t_21.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_23.p(),
                    InitializerListStringView {
                        __begin: {
                            t_22 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"epochMilliseconds".as_ptr(),
                                    __size: 17,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"epochNanoseconds".as_ptr(),
                                    __size: 16,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_22
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 2,
                    },
                );
                t_23.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_12, VectorBuiltinFunction);
            rt::temp!(t_13, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_13.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.Instant".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalInstant,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [of(JsType::BigInt)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_12.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_11 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalInstant,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"InstantString".as_ptr(),
                                                            __size: 13,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"fromEpochMilliseconds".as_ptr(),
                                            __size: 21,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalInstant,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [int()];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"fromEpochNanoseconds".as_ptr(),
                                            __size: 20,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalInstant,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_8.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_7 = [of(JsType::BigInt)];
                                                        &raw const t_7
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_8.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_10.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_9 = [
                                                            instance(JsType::TemporalInstant),
                                                            instance(JsType::TemporalInstant),
                                                        ];
                                                        &raw const t_9
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_10.live()
                                        },
                                    ),
                                ];
                                &raw const t_11
                            } as *const BuiltinFunction,
                            __size: 4,
                        },
                    );
                    t_12.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_13.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_16, VectorArgSpec);
            rt::temp!(t_17, VectorArgSpec);
            let mut t_18 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_19, VectorArgSpec);
            let mut t_20 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_21, VectorBuiltinFunction);
            let mut t_22 = rt::room!([basic_string_view<i8, CharTraitsI8>; 6]);
            rt::temp!(t_23, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_21.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_20 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [time_duration_like];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [time_duration_like];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalTimeLike".as_ptr(),
                                                        __size: 16,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [
                                                    instance(JsType::TemporalPlainTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [
                                                    instance(JsType::TemporalPlainTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"round".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalRoundTo".as_ptr(),
                                                    __size: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [instance(JsType::TemporalPlainTime)];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_17.p() = VectorArgSpec::new();
                                    t_17.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_19.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_18 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_18
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_19.live()
                                },
                            ),
                        ];
                        &raw const t_20
                    } as *const BuiltinFunction,
                    __size: 10,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalPlainTime, t_21.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_23.p(),
                    InitializerListStringView {
                        __begin: {
                            t_22 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"hour".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"minute".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"second".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"millisecond".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"microsecond".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"nanosecond".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_22
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 6,
                    },
                );
                t_23.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 6]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.PlainTime".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalPlainTime,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    opt(environment::range(0, 23)),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 59)),
                                    opt(environment::range(0, 999)),
                                    opt(environment::range(0, 999)),
                                    opt(environment::range(0, 999)),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 6,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"PlainTimeString".as_ptr(),
                                                                __size: 15,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"TemporalOverflowOptions".as_ptr(),
                                                                __size: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalPlainTime),
                                                            instance(JsType::TemporalPlainTime),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        rt::object!(
            date_properties = VectorStringViewAllocator::construct_from_initializer_list(InitializerListStringView {
                __begin: &[
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"calendarId".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"era".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"eraYear".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"year".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"month".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"monthCode".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"day".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"dayOfWeek".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"dayOfYear".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"weekOfYear".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"yearOfWeek".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"daysInWeek".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"daysInMonth".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"daysInYear".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"monthsInYear".as_ptr(),
                        __size: 12,
                        _of: std::marker::PhantomData
                    },
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"inLeapYear".as_ptr(),
                        __size: 10,
                        _of: std::marker::PhantomData
                    }
                ] as *const [basic_string_view<i8, CharTraitsI8>; 16]
                    as *const basic_string_view<i8, CharTraitsI8>,
                __size: 16
            })
        );
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_16, VectorArgSpec);
            let mut t_17 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_18, VectorArgSpec);
            let mut t_19 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_20, VectorArgSpec);
            let mut t_21 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_22, VectorArgSpec);
            rt::temp!(t_23, VectorArgSpec);
            let mut t_24 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_25, VectorArgSpec);
            let mut t_26 = rt::room!([BuiltinFunction; 14]);
            rt::temp!(t_27, VectorBuiltinFunction);
            rt::temp!(t_28, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_27.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_26 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainYearMonth".as_ptr(),
                                    __size: 16,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainYearMonth,
                                {
                                    *t.p() = VectorArgSpec::new();
                                    t.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainMonthDay".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainMonthDay,
                                {
                                    *t_2.p() = VectorArgSpec::new();
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDateFields".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withCalendar".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Calendar".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [
                                                    instance(JsType::TemporalPlainDate),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDateDifference".as_ptr(),
                                                        __size: 22,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [
                                                    instance(JsType::TemporalPlainDate),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDateDifference".as_ptr(),
                                                        __size: 22,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [instance(JsType::TemporalPlainDate)];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDateTime".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_18.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_17 = [opt(instance(JsType::TemporalPlainTime))];
                                                &raw const t_17
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_18.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toZonedDateTime".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_20.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_19 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToZonedOptions".as_ptr(),
                                                    __size: 22,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_19
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_20.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_22.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_21 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_21
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_22.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_23.p() = VectorArgSpec::new();
                                    t_23.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_25.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_24 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_24
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_25.live()
                                },
                            ),
                        ];
                        &raw const t_26
                    } as *const BuiltinFunction,
                    __size: 14,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalPlainDate, t_27.live(), {
                VectorStringViewAllocator::construct_copy(t_28.p(), date_properties);
                t_28.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 4]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.PlainDate".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalPlainDate,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    environment::range(1900, 2100),
                                    environment::range(1, 12),
                                    environment::range(1, 28),
                                    opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Calendar".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainDate,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"PlainDateString".as_ptr(),
                                                                __size: 15,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"TemporalOverflowOptions".as_ptr(),
                                                                __size: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalPlainDate),
                                                            instance(JsType::TemporalPlainDate),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        rt::object!(date_time_properties = VectorStringViewAllocator::construct_copy(date_properties));
        {
            rt::local!(t, [*const i8; 6]);
            *(t as *mut *const i8) = c"hour".as_ptr();
            *(t as *mut *const i8).add(1) = c"minute".as_ptr();
            *(t as *mut *const i8).add(2) = c"second".as_ptr();
            *(t as *mut *const i8).add(3) = c"millisecond".as_ptr();
            *(t as *mut *const i8).add(4) = c"microsecond".as_ptr();
            *(t as *mut *const i8).add(5) = c"nanosecond".as_ptr();
            let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 6 };
            for at_9 in rt::each(range.begin(), range.end()) {
                let p = basic_string_view::<i8, CharTraitsI8>::from_s(*at_9);
                VectorStringViewAllocator::push_back(date_time_properties, p);
            }
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_16, VectorArgSpec);
            let mut t_17 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_18, VectorArgSpec);
            let mut t_19 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_20, VectorArgSpec);
            rt::temp!(t_21, VectorArgSpec);
            rt::temp!(t_22, VectorArgSpec);
            let mut t_23 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_24, VectorArgSpec);
            rt::temp!(t_25, VectorArgSpec);
            let mut t_26 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_27, VectorArgSpec);
            let mut t_28 = rt::room!([BuiltinFunction; 15]);
            rt::temp!(t_29, VectorBuiltinFunction);
            rt::temp!(t_30, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_29.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_28 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDateTimeLike".as_ptr(),
                                                        __size: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withPlainTime".as_ptr(),
                                    __size: 13,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [opt(instance(JsType::TemporalPlainTime))];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withCalendar".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Calendar".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [
                                                    instance(JsType::TemporalPlainDateTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [
                                                    instance(JsType::TemporalPlainDateTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"round".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalRoundTo".as_ptr(),
                                                    __size: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_18.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_17 = [instance(JsType::TemporalPlainDateTime)];
                                                &raw const t_17
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_18.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toZonedDateTime".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_20.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_19 = [
                                                    enum_(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TimeZone".as_ptr(),
                                                        __size: 8,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalZonedOptions".as_ptr(),
                                                        __size: 20,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_19
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_20.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDate".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    *t_21.p() = VectorArgSpec::new();
                                    t_21.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainTime".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    *t_22.p() = VectorArgSpec::new();
                                    t_22.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_24.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_23 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_23
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_24.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_25.p() = VectorArgSpec::new();
                                    t_25.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_27.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_26 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_26
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_27.live()
                                },
                            ),
                        ];
                        &raw const t_28
                    } as *const BuiltinFunction,
                    __size: 15,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalPlainDateTime, t_29.live(), {
                VectorStringViewAllocator::construct_copy(t_30.p(), date_time_properties);
                t_30.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 10]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.PlainDateTime".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalPlainDateTime,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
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
                                    opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Calendar".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 10,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainDateTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"PlainDateTimeString".as_ptr(),
                                                                __size: 19,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"TemporalOverflowOptions".as_ptr(),
                                                                __size: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalPlainDateTime),
                                                            instance(JsType::TemporalPlainDateTime),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_16, VectorArgSpec);
            rt::temp!(t_17, VectorArgSpec);
            let mut t_18 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_19, VectorArgSpec);
            let mut t_20 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_21, VectorBuiltinFunction);
            let mut t_22 = rt::room!([basic_string_view<i8, CharTraitsI8>; 10]);
            rt::temp!(t_23, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_21.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_20 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainYearMonth,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalYearMonthLike".as_ptr(),
                                                        __size: 21,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainYearMonth,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalYearMonthDurationLike".as_ptr(),
                                                        __size: 29,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainYearMonth,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalYearMonthDurationLike".as_ptr(),
                                                        __size: 29,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [instance(JsType::TemporalPlainYearMonth)];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [instance(JsType::TemporalPlainYearMonth)];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [instance(JsType::TemporalPlainYearMonth)];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDate".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalMonthDayLike".as_ptr(),
                                                    __size: 20,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_17.p() = VectorArgSpec::new();
                                    t_17.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_19.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_18 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_18
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_19.live()
                                },
                            ),
                        ];
                        &raw const t_20
                    } as *const BuiltinFunction,
                    __size: 10,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalPlainYearMonth, t_21.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_23.p(),
                    InitializerListStringView {
                        __begin: {
                            t_22 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"calendarId".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"era".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"eraYear".as_ptr(),
                                    __size: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"year".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"month".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"monthCode".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"daysInMonth".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"daysInYear".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"monthsInYear".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"inLeapYear".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_22
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 10,
                    },
                );
                t_23.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.PlainYearMonth".as_ptr(),
                    __size: 23,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalPlainYearMonth,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [environment::range(1900, 2100), environment::range(1, 12)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainYearMonth,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"PlainYearMonthString".as_ptr(),
                                                                __size: 20,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"TemporalOverflowOptions".as_ptr(),
                                                                __size: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalPlainYearMonth),
                                                            instance(JsType::TemporalPlainYearMonth),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            rt::temp!(t_9, VectorArgSpec);
            let mut t_10 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_11, VectorArgSpec);
            let mut t_12 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_13, VectorBuiltinFunction);
            let mut t_14 = rt::room!([basic_string_view<i8, CharTraitsI8>; 3]);
            rt::temp!(t_15, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_13.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_12 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainMonthDay,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalMonthDayLike".as_ptr(),
                                                        __size: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [instance(JsType::TemporalPlainMonthDay)];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDate".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalYearMonthLike".as_ptr(),
                                                    __size: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalToString".as_ptr(),
                                                    __size: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_9.p() = VectorArgSpec::new();
                                    t_9.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_11.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_10 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_10
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_11.live()
                                },
                            ),
                        ];
                        &raw const t_12
                    } as *const BuiltinFunction,
                    __size: 6,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalPlainMonthDay, t_13.live(), {
                VectorStringViewAllocator::construct_from_initializer_list(
                    t_15.p(),
                    InitializerListStringView {
                        __begin: {
                            t_14 = [
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"calendarId".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"monthCode".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"day".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_14
                        } as *const basic_string_view<i8, CharTraitsI8>,
                        __size: 3,
                    },
                );
                t_15.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_6, VectorBuiltinFunction);
            rt::temp!(t_7, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_7.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.PlainMonthDay".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalPlainMonthDay,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [environment::range(1, 12), environment::range(1, 28)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_6.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_5 = [EnvironmentAddTypedModelClosure_2::call(
                                    &raw const sig,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"from".as_ptr(),
                                        __size: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    JsType::TemporalPlainMonthDay,
                                    {
                                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                                            t_4.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin: {
                                                    t_3 = [
                                                        enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"PlainMonthDayString".as_ptr(),
                                                            __size: 19,
                                                            _of: std::marker::PhantomData,
                                                        }),
                                                        opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"TemporalOverflowOptions".as_ptr(),
                                                            __size: 23,
                                                            _of: std::marker::PhantomData,
                                                        })),
                                                    ];
                                                    &raw const t_3
                                                }
                                                    as *const ArgSpec,
                                                __size: 2,
                                            },
                                        );
                                        t_4.live()
                                    },
                                )];
                                &raw const t_5
                            } as *const BuiltinFunction,
                            __size: 1,
                        },
                    );
                    t_6.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_7.live());
        }
        rt::object!(zoned_properties = VectorStringViewAllocator::construct_copy(date_time_properties));
        {
            rt::local!(t, [*const i8; 6]);
            *(t as *mut *const i8) = c"timeZoneId".as_ptr();
            *(t as *mut *const i8).add(1) = c"epochMilliseconds".as_ptr();
            *(t as *mut *const i8).add(2) = c"epochNanoseconds".as_ptr();
            *(t as *mut *const i8).add(3) = c"offsetNanoseconds".as_ptr();
            *(t as *mut *const i8).add(4) = c"offset".as_ptr();
            *(t as *mut *const i8).add(5) = c"hoursInDay".as_ptr();
            let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 6 };
            for at_10 in rt::each(range.begin(), range.end()) {
                let p = basic_string_view::<i8, CharTraitsI8>::from_s(*at_10);
                VectorStringViewAllocator::push_back(zoned_properties, p);
            }
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_12, VectorArgSpec);
            let mut t_13 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_14, VectorArgSpec);
            let mut t_15 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_16, VectorArgSpec);
            let mut t_17 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_18, VectorArgSpec);
            let mut t_19 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_20, VectorArgSpec);
            rt::temp!(t_21, VectorArgSpec);
            let mut t_22 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_23, VectorArgSpec);
            rt::temp!(t_24, VectorArgSpec);
            rt::temp!(t_25, VectorArgSpec);
            rt::temp!(t_26, VectorArgSpec);
            rt::temp!(t_27, VectorArgSpec);
            let mut t_28 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_29, VectorArgSpec);
            rt::temp!(t_30, VectorArgSpec);
            let mut t_31 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_32, VectorArgSpec);
            let mut t_33 = rt::room!([BuiltinFunction; 19]);
            rt::temp!(t_34, VectorBuiltinFunction);
            rt::temp!(t_35, VectorStringViewAllocator);
            VectorBuiltinFunction::construct_from_initializer_list(
                t_34.p(),
                initializer_list::<BuiltinFunction> {
                    __begin: {
                        t_33 = [
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"with".as_ptr(),
                                    __size: 4,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_2.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t = [
                                                    options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDateTimeLike".as_ptr(),
                                                        __size: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalZonedOptions".as_ptr(),
                                                        __size: 20,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withPlainTime".as_ptr(),
                                    __size: 13,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_4.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_3 = [opt(instance(JsType::TemporalPlainTime))];
                                                &raw const t_3
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withCalendar".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_6.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_5 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Calendar".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_5
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"withTimeZone".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_8.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_7 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TimeZone".as_ptr(),
                                                    __size: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_7
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"add".as_ptr(),
                                    __size: 3,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_10.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_9 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_9
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_10.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"subtract".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_12.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_11 = [
                                                    duration_like,
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalOverflowOptions".as_ptr(),
                                                        __size: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_11
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"until".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_14.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_13 = [
                                                    instance(JsType::TemporalZonedDateTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_13
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_14.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"since".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalDuration,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_16.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_15 = [
                                                    instance(JsType::TemporalZonedDateTime),
                                                    opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                        __data: c"TemporalDifference".as_ptr(),
                                                        __size: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_15
                                            } as *const ArgSpec,
                                            __size: 2,
                                        },
                                    );
                                    t_16.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"round".as_ptr(),
                                    __size: 5,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_18.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_17 = [options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalRoundTo".as_ptr(),
                                                    __size: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_17
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_18.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"equals".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Boolean,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_20.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_19 = [instance(JsType::TemporalZonedDateTime)];
                                                &raw const t_19
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_20.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"startOfDay".as_ptr(),
                                    __size: 10,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalZonedDateTime,
                                {
                                    *t_21.p() = VectorArgSpec::new();
                                    t_21.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"getTimeZoneTransition".as_ptr(),
                                    __size: 21,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::Unknown,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_23.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_22 = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalDirection".as_ptr(),
                                                    __size: 17,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_22
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_23.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toInstant".as_ptr(),
                                    __size: 9,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalInstant,
                                {
                                    *t_24.p() = VectorArgSpec::new();
                                    t_24.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDate".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDate,
                                {
                                    *t_25.p() = VectorArgSpec::new();
                                    t_25.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainTime".as_ptr(),
                                    __size: 11,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainTime,
                                {
                                    *t_26.p() = VectorArgSpec::new();
                                    t_26.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toPlainDateTime".as_ptr(),
                                    __size: 15,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::TemporalPlainDateTime,
                                {
                                    *t_27.p() = VectorArgSpec::new();
                                    t_27.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toString".as_ptr(),
                                    __size: 8,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_29.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_28 = [opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"TemporalZonedToString".as_ptr(),
                                                    __size: 21,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_28
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_29.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toJSON".as_ptr(),
                                    __size: 6,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    *t_30.p() = VectorArgSpec::new();
                                    t_30.live()
                                },
                            ),
                            EnvironmentAddTypedModelClosure_2::call(
                                &raw const sig,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"toLocaleString".as_ptr(),
                                    __size: 14,
                                    _of: std::marker::PhantomData,
                                },
                                JsType::String,
                                {
                                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                                        t_32.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin: {
                                                t_31 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                    __data: c"Locale".as_ptr(),
                                                    __size: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_31
                                            } as *const ArgSpec,
                                            __size: 1,
                                        },
                                    );
                                    t_32.live()
                                },
                            ),
                        ];
                        &raw const t_33
                    } as *const BuiltinFunction,
                    __size: 19,
                },
            );
            EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::TemporalZonedDateTime, t_34.live(), {
                VectorStringViewAllocator::construct_copy(t_35.p(), zoned_properties);
                t_35.live()
            });
        }
        {
            let mut t = rt::room!([ArgSpec; 3]);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_8, VectorBuiltinFunction);
            rt::temp!(t_9, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_7::call(
                t_9.p(),
                &raw const constructor,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.ZonedDateTime".as_ptr(),
                    __size: 22,
                    _of: std::marker::PhantomData,
                },
                JsType::TemporalZonedDateTime,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    of(JsType::BigInt),
                                    enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"TimeZone".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    }),
                                    opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"Calendar".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 3,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_8.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_7 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"from".as_ptr(),
                                            __size: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalZonedDateTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [
                                                            enum_(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"ZonedDateTimeString".as_ptr(),
                                                                __size: 19,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            opt(options(basic_string_view::<i8, CharTraitsI8> {
                                                                __data: c"TemporalZonedOptions".as_ptr(),
                                                                __size: 20,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"compare".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::Number,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [
                                                            instance(JsType::TemporalZonedDateTime),
                                                            instance(JsType::TemporalZonedDateTime),
                                                        ];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 2,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                ];
                                &raw const t_7
                            } as *const BuiltinFunction,
                            __size: 2,
                        },
                    );
                    t_8.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_9.live());
        }
        {
            rt::temp!(t, VectorArgSpec);
            rt::temp!(t_2, VectorArgSpec);
            let mut t_3 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_4, VectorArgSpec);
            let mut t_5 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_6, VectorArgSpec);
            let mut t_7 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_8, VectorArgSpec);
            let mut t_9 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_10, VectorArgSpec);
            let mut t_11 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_12, VectorBuiltinFunction);
            rt::temp!(t_13, VectorStringViewAllocator);
            rt::temp!(t_14, BuiltinGlobal);
            EnvironmentAddTypedModelClosure_8::call(
                t_14.p(),
                &raw const ns,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"Temporal.Now".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorBuiltinFunction::construct_from_initializer_list(
                        t_12.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin: {
                                t_11 = [
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"instant".as_ptr(),
                                            __size: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalInstant,
                                        {
                                            *t.p() = VectorArgSpec::new();
                                            t.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"timeZoneId".as_ptr(),
                                            __size: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::String,
                                        {
                                            *t_2.p() = VectorArgSpec::new();
                                            t_2.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"plainDateISO".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainDate,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_4.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_3 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"TimeZone".as_ptr(),
                                                            __size: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_3
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"plainTimeISO".as_ptr(),
                                            __size: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_6.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_5 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"TimeZone".as_ptr(),
                                                            __size: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_5
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_6.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"plainDateTimeISO".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalPlainDateTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_8.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_7 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"TimeZone".as_ptr(),
                                                            __size: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_7
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_8.live()
                                        },
                                    ),
                                    EnvironmentAddTypedModelClosure_2::call(
                                        &raw const sig,
                                        basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"zonedDateTimeISO".as_ptr(),
                                            __size: 16,
                                            _of: std::marker::PhantomData,
                                        },
                                        JsType::TemporalZonedDateTime,
                                        {
                                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                                t_10.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin: {
                                                        t_9 = [opt(enum_(basic_string_view::<i8, CharTraitsI8> {
                                                            __data: c"TimeZone".as_ptr(),
                                                            __size: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_9
                                                    }
                                                        as *const ArgSpec,
                                                    __size: 1,
                                                },
                                            );
                                            t_10.live()
                                        },
                                    ),
                                ];
                                &raw const t_11
                            } as *const BuiltinFunction,
                            __size: 6,
                        },
                    );
                    t_12.live()
                },
                {
                    *t_13.p() = VectorStringViewAllocator::new();
                    t_13.live()
                },
            );
            EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_14.live());
        }
        // --- Intl.Locale (row 13)
        // ---------------------------------------------------

        // Fuzzilli: jsIntlLocale and jsIntlLocaleConstructor.
        {
            rt::scoped!(VectorBuiltinFunction, list = VectorBuiltinFunction::new());
            {
                rt::local!(t, [*const i8; 5]);
                *(t as *mut *const i8) = c"getCalendars".as_ptr();
                *(t as *mut *const i8).add(1) = c"getCollations".as_ptr();
                *(t as *mut *const i8).add(2) = c"getHourCycles".as_ptr();
                *(t as *mut *const i8).add(3) = c"getNumberingSystems".as_ptr();
                *(t as *mut *const i8).add(4) = c"getTimeZones".as_ptr();
                let range = initializer_list::<*const i8> { __begin: t as *const *const i8, __size: 5 };
                for name in rt::values(range.begin(), range.end()) {
                    VectorBuiltinFunction::push_back_move_move_2(
                        &raw mut list,
                        &mut EnvironmentAddTypedModelClosure_2::call(
                            &raw const sig,
                            basic_string_view::<i8, CharTraitsI8>::from_s(name),
                            JsType::Array,
                            &mut rt::scoped(VectorArgSpec::new()).0,
                        ),
                    );
                }
            }
            VectorBuiltinFunction::push_back_move_move_2(
                &raw mut list,
                &mut EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getTextInfo".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Object,
                    &mut rt::scoped(VectorArgSpec::new()).0,
                ),
            );
            VectorBuiltinFunction::push_back_move_move_2(
                &raw mut list,
                &mut EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"getWeekInfo".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    JsType::Object,
                    &mut rt::scoped(VectorArgSpec::new()).0,
                ),
            );
            VectorBuiltinFunction::push_back_move_move_2(
                &raw mut list,
                &mut EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"maximize".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    JsType::IntlLocale,
                    &mut rt::scoped(VectorArgSpec::new()).0,
                ),
            );
            VectorBuiltinFunction::push_back_move_move_2(
                &raw mut list,
                &mut EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"minimize".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    JsType::IntlLocale,
                    &mut rt::scoped(VectorArgSpec::new()).0,
                ),
            );
            VectorBuiltinFunction::push_back_move_move_2(
                &raw mut list,
                &mut EnvironmentAddTypedModelClosure_2::call(
                    &raw const sig,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"toString".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                    JsType::String,
                    &mut rt::scoped(VectorArgSpec::new()).0,
                ),
            );
            {
                rt::temp!(t, VectorBuiltinFunction);
                let mut t_2 = rt::room!([basic_string_view<i8, CharTraitsI8>; 11]);
                rt::temp!(t_3, VectorStringViewAllocator);
                *t.p() = VectorBuiltinFunction::new_move(&raw mut list);
                EnvironmentAddTypedModelClosure_5::call(&raw const methods, JsType::IntlLocale, t.live(), {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_3.p(),
                        InitializerListStringView {
                            __begin: {
                                t_2 = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"baseName".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"calendar".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"caseFirst".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"collation".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"hourCycle".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"language".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"numberingSystem".as_ptr(),
                                        __size: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"numeric".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"region".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"script".as_ptr(),
                                        __size: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"variants".as_ptr(),
                                        __size: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_2
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 11,
                        },
                    );
                    t_3.live()
                });
            }
            {
                let mut t = rt::room!([ArgSpec; 2]);
                rt::temp!(t_2, VectorArgSpec);
                rt::temp!(t_3, VectorBuiltinFunction);
                rt::temp!(t_4, BuiltinGlobal);
                EnvironmentAddTypedModelClosure_7::call(
                    t_4.p(),
                    &raw const constructor,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"Intl.Locale".as_ptr(),
                        __size: 11,
                        _of: std::marker::PhantomData,
                    },
                    JsType::IntlLocale,
                    {
                        VectorArgSpec::construct_from_initializer_list_arg_spec(
                            t_2.p(),
                            initializer_list::<ArgSpec> {
                                __begin: {
                                    t = [
                                        enum_(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"Locale".as_ptr(),
                                            __size: 6,
                                            _of: std::marker::PhantomData,
                                        }),
                                        opt(options(basic_string_view::<i8, CharTraitsI8> {
                                            __data: c"IntlLocaleOptions".as_ptr(),
                                            __size: 17,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t
                                } as *const ArgSpec,
                                __size: 2,
                            },
                        );
                        t_2.live()
                    },
                    {
                        *t_3.p() = VectorBuiltinFunction::new();
                        t_3.live()
                    },
                );
                EnvironmentAddTypedModelClosure_6::call(&raw const declare, t_4.live());
            }
        }
        // --- d8 shell APIs (gap item 18): signatures for discovered paths ---------

        // d8-test.cc checks these arguments. Fuzzilli: V8CommonProfile.swift,
        // V8InterceptorObjectGenerator and V8AccessCheckedObjectGenerator.
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"AccessPolicy".as_ptr(),
                    __size: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"same-context".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"security-token".as_ptr(),
                                        __size: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8.test".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"createInterceptorObject".as_ptr(),
                    __size: 23,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [callback(1)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8.test".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"createAccessCheckedObject".as_ptr(),
                    __size: 25,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [enum_(basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"AccessPolicy".as_ptr(),
                                    __size: 12,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8.test".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"createAccessCheckedInterceptorObject".as_ptr(),
                    __size: 36,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"AccessPolicy".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                    callback(1),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"d8.test".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"setAccessPolicy".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Nullish,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    of(JsType::Object),
                                    enum_(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"AccessPolicy".as_ptr(),
                                        __size: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([*const i8; 4]);
            *(&raw mut t as *mut *const i8) = c"createExternalizableString".as_ptr();
            *(&raw mut t as *mut *const i8).add(1) = c"createExternalizableTwoByteString".as_ptr();
            *(&raw mut t as *mut *const i8).add(2) = c"externalizeString".as_ptr();
            *(&raw mut t as *mut *const i8).add(3) = c"isOneByteString".as_ptr();
            let range = initializer_list::<*const i8> { __begin: &raw mut t as *const *const i8, __size: 4 };
            for name in rt::values(range.begin(), range.end()) {
                {
                    let mut t_2 = rt::room!([ArgSpec; 1]);
                    rt::temp!(t_3, VectorArgSpec);
                    EnvironmentAddTypedModelClosure_11::call(
                        &raw const discovered,
                        basic_string_view::<i8, CharTraitsI8>::from_s(name),
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: rt::EMPTY.as_ptr(),
                            __size: 0,
                            _of: std::marker::PhantomData,
                        },
                        false,
                        JsType::Unknown,
                        {
                            VectorArgSpec::construct_from_initializer_list_arg_spec(
                                t_3.p(),
                                initializer_list::<ArgSpec> {
                                    __begin: {
                                        t_2 = [of(JsType::String)];
                                        &raw const t_2
                                    } as *const ArgSpec,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        },
                    );
                }
            }
        }
        // --- WebAssembly JS API objects (section (d), row 14) ---------------------

        // Fuzzilli: jsWebAssembly and its descriptors. The descriptors need some
        // keys, and the values follow the descriptor.
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 2]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WasmTableElement".as_ptr(),
                    __size: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"anyfunc".as_ptr(),
                                        __size: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"externref".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([basic_string_view<i8, CharTraitsI8>; 4]);
            rt::temp!(t_2, VectorStringViewAllocator);
            EnvironmentAddTypedModelClosure_9::call(
                &raw const enums,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WasmGlobalType".as_ptr(),
                    __size: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    VectorStringViewAllocator::construct_from_initializer_list(
                        t_2.p(),
                        InitializerListStringView {
                            __begin: {
                                t = [
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"i32".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"f32".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"f64".as_ptr(),
                                        __size: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"externref".as_ptr(),
                                        __size: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t
                            } as *const basic_string_view<i8, CharTraitsI8>,
                            __size: 4,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            rt::temp!(t, OptionsBag);
            let v = t.p();
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmMemoryDescriptor".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            };
            let mut t_2: [OptionKey; 3] = [
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"initial".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: environment::range(0, 2),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"maximum".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: environment::range(2, 8),
                    required: false,
                },
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"shared".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                    value: of(JsType::Boolean),
                    required: false,
                },
            ];
            VectorOptionKey::construct_from_initializer_list_option_key(
                &raw mut (*v).keys,
                initializer_list::<OptionKey> { __begin: &raw const t_2 as *const OptionKey, __size: 3 },
            );
            (*v).min_keys = 0;
            VectorOptionsBag::push_back_move_move_6(&raw mut (*this).options, t.live());
        }
        {
            rt::temp!(t, OptionsBag);
            let v = t.p();
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmTableDescriptor".as_ptr(),
                __size: 19,
                _of: std::marker::PhantomData,
            };
            let mut t_2: [OptionKey; 3] = [
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"element".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: enum_(basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WasmTableElement".as_ptr(),
                        __size: 16,
                        _of: std::marker::PhantomData,
                    }),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"initial".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: environment::range(0, 4),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"maximum".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: environment::range(4, 8),
                    required: false,
                },
            ];
            VectorOptionKey::construct_from_initializer_list_option_key(
                &raw mut (*v).keys,
                initializer_list::<OptionKey> { __begin: &raw const t_2 as *const OptionKey, __size: 3 },
            );
            (*v).min_keys = 0;
            VectorOptionsBag::push_back_move_move_6(&raw mut (*this).options, t.live());
        }
        {
            rt::temp!(t, OptionsBag);
            let v = t.p();
            (*v).name = basic_string_view::<i8, CharTraitsI8> {
                __data: c"WasmGlobalDescriptor".as_ptr(),
                __size: 20,
                _of: std::marker::PhantomData,
            };
            let mut t_2: [OptionKey; 2] = [
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"value".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                    value: enum_(basic_string_view::<i8, CharTraitsI8> {
                        __data: c"WasmGlobalType".as_ptr(),
                        __size: 14,
                        _of: std::marker::PhantomData,
                    }),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, CharTraitsI8> {
                        __data: c"mutable".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: of(JsType::Boolean),
                    required: false,
                },
            ];
            VectorOptionKey::construct_from_initializer_list_option_key(
                &raw mut (*v).keys,
                initializer_list::<OptionKey> { __begin: &raw const t_2 as *const OptionKey, __size: 2 },
            );
            (*v).min_keys = 0;
            VectorOptionsBag::push_back_move_move_6(&raw mut (*this).options, t.live());
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WebAssembly.Memory".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [options(basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"WasmMemoryDescriptor".as_ptr(),
                                    __size: 20,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WebAssembly.Table".as_ptr(),
                    __size: 17,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [options(basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"WasmTableDescriptor".as_ptr(),
                                    __size: 19,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 2]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WebAssembly.Global".as_ptr(),
                    __size: 18,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: rt::EMPTY.as_ptr(),
                    __size: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Object,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [
                                    options(basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"WasmGlobalDescriptor".as_ptr(),
                                        __size: 20,
                                        _of: std::marker::PhantomData,
                                    }),
                                    opt(of(JsType::Number)),
                                ];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 2,
                        },
                    );
                    t_2.live()
                },
            );
        }
        {
            let mut t = rt::room!([ArgSpec; 1]);
            rt::temp!(t_2, VectorArgSpec);
            EnvironmentAddTypedModelClosure_11::call(
                &raw const discovered,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"WebAssembly".as_ptr(),
                    __size: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"validate".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
                false,
                JsType::Boolean,
                {
                    VectorArgSpec::construct_from_initializer_list_arg_spec(
                        t_2.p(),
                        initializer_list::<ArgSpec> {
                            __begin: {
                                t = [instance(JsType::TypedArray)];
                                &raw const t
                            } as *const ArgSpec,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_2 {
    pub this_: *mut Environment,
}

impl EnvironmentAddTypedModelClosure_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        result: JsType,
        params: *mut VectorArgSpec,
    ) -> BuiltinFunction {
        let mut f = BuiltinFunction::new();
        f.name = name;
        f.result = result;
        let mut optional = false;
        for i in 0..VectorArgSpec::size(params) {
            let p = VectorArgSpec::index(params, i) as *const ArgSpec;
            if i < 3 {
                *(&raw mut f.args as *mut JsType).add(i) = coarse_type(p);
            }
            optional = optional || (*p).optional;
            if !optional {
                f.min_args = f.min_args.wrapping_add(1);
            }
            f.max_args = f.max_args.wrapping_add(if (*p).rest { 2 } else { 1 });
        }
        f.params = Environment::keep_params((*this).this_, &mut rt::scoped(VectorArgSpec::new_move(params)).0);
        f
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_3 {
    pub this_: *mut Environment,
}

impl EnvironmentAddTypedModelClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut BuiltinType {
        for t in rt::each(
            VectorBuiltinType::begin(&raw mut (*(*this).this_).types).__i,
            VectorBuiltinType::end(&raw mut (*(*this).this_).types).__i,
        ) {
            if (*t).type_ == type_ {
                return t;
            }
        }
        VectorBuiltinType::push_back_move_move_6(
            &raw mut (*(*this).this_).types,
            &mut rt::scoped(BuiltinType {
                type_,
                methods: VectorBuiltinFunction::new(),
                properties: VectorStringViewAllocator::new(),
                writable: VectorStringViewAllocator::new(),
            })
            .0,
        );
        VectorBuiltinType::back(&raw mut (*(*this).this_).types)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_5 {
    pub type_of: *mut EnvironmentAddTypedModelClosure_3,
}

impl EnvironmentAddTypedModelClosure_5 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        type_: JsType,
        list: *mut VectorBuiltinFunction,
        properties: *mut VectorStringViewAllocator,
    ) {
        let t = EnvironmentAddTypedModelClosure_3::call((*this).type_of, type_);
        for f in rt::each(VectorBuiltinFunction::begin(list).__i, VectorBuiltinFunction::end(list).__i) {
            let mut replaced = false;
            for old in rt::each(
                VectorBuiltinFunction::begin(&raw mut (*t).methods).__i,
                VectorBuiltinFunction::end(&raw mut (*t).methods).__i,
            ) {
                if eq((*old).name, (*f).name) {
                    *old = *f;
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                VectorBuiltinFunction::push_back_5(&raw mut (*t).methods, f);
            }
        }
        for p in
            rt::values(VectorStringViewAllocator::begin(properties).__i, VectorStringViewAllocator::end(properties).__i)
        {
            if eq_wrap_iter::<basic_string_view<i8, CharTraitsI8>>(
                find_ptr___wrap_iter::<*mut basic_string_view<i8, CharTraitsI8>, basic_string_view<i8, CharTraitsI8>>(
                    VectorStringViewAllocator::begin(&raw mut (*t).properties),
                    VectorStringViewAllocator::end(&raw mut (*t).properties),
                    &raw const p,
                ),
                VectorStringViewAllocator::end(&raw mut (*t).properties),
            ) {
                VectorStringViewAllocator::push_back(&raw mut (*t).properties, p);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_4 {
    pub this_: *mut Environment,
}

impl EnvironmentAddTypedModelClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> *mut BuiltinGlobal {
        for g in rt::each(
            VectorBuiltinGlobalAllocator::begin(&raw mut (*(*this).this_).globals).__i,
            VectorBuiltinGlobalAllocator::end(&raw mut (*(*this).this_).globals).__i,
        ) {
            if eq((*g).name, name) {
                return g;
            }
        }
        std::ptr::null_mut::<BuiltinGlobal>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_6 {
    pub this_: *mut Environment,
    pub global: *mut EnvironmentAddTypedModelClosure_4,
}

impl EnvironmentAddTypedModelClosure_6 {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *mut BuiltinGlobal) {
        if !(*g).params.empty() {
            let mut f = BuiltinFunction::new();
            f.name = (*g).name;
            f.min_args = (*g).min_args;
            f.max_args = (*g).max_args;
            f.result = (*g).instance_type;
            f.params = (*g).params;
            VectorDiscoveredSignatureEntry::push_back_move_move_2(
                &raw mut (*(*this).this_).discovered_signatures,
                &mut DiscoveredSignatureEntry {
                    path: (*g).name,
                    member: basic_string_view::<i8, CharTraitsI8>::new(),
                    prototype: false,
                    function: f,
                },
            );
        }
        let old = EnvironmentAddTypedModelClosure_4::call((*this).global, (*g).name);
        if old.is_null() {
            VectorBuiltinGlobalAllocator::push_back_move_move_6(&raw mut (*(*this).this_).globals, g);
            return;
        }
        if !(*g).params.empty() {
            (*old).params = (*g).params;
            (*old).min_args = (*g).min_args;
            (*old).max_args = (*g).max_args;
        }
        for f in rt::each(
            VectorBuiltinFunction::begin(&raw mut (*g).static_methods).__i,
            VectorBuiltinFunction::end(&raw mut (*g).static_methods).__i,
        ) {
            let mut replaced = false;
            for m in rt::each(
                VectorBuiltinFunction::begin(&raw mut (*old).static_methods).__i,
                VectorBuiltinFunction::end(&raw mut (*old).static_methods).__i,
            ) {
                if eq((*m).name, (*f).name) {
                    *m = *f;
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                VectorBuiltinFunction::push_back_5(&raw mut (*old).static_methods, f);
            }
        }
        for p in rt::values(
            VectorStringViewAllocator::begin(&raw mut (*g).static_properties).__i,
            VectorStringViewAllocator::end(&raw mut (*g).static_properties).__i,
        ) {
            VectorStringViewAllocator::push_back(&raw mut (*old).static_properties, p);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_7 {
    pub sig: *mut EnvironmentAddTypedModelClosure_2,
}

impl EnvironmentAddTypedModelClosure_7 {
    #[inline]
    pub unsafe fn call(
        ret: *mut BuiltinGlobal,
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        instance: JsType,
        params: *mut VectorArgSpec,
        statics: *mut VectorBuiltinFunction,
    ) {
        let f = EnvironmentAddTypedModelClosure_2::call(
            (*this).sig,
            name,
            instance,
            &mut rt::scoped(VectorArgSpec::new_move(params)).0,
        );
        *ret = BuiltinGlobal {
            name,
            type_: JsType::Class,
            constructible: true,
            instance_type: instance,
            min_args: f.min_args,
            max_args: f.max_args,
            static_methods: VectorBuiltinFunction::new_move(statics),
            static_properties: VectorStringViewAllocator::new(),
            params: span::<ArgSpec, *const ArgSpec>::new(),
        };
        let _g = rt::guard(ret);
        (*ret).params = f.params;
        core::mem::forget(_g);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_8 {
    pub _empty: u8,
}

impl EnvironmentAddTypedModelClosure_8 {
    #[inline]
    pub unsafe fn call(
        ret: *mut BuiltinGlobal,
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        statics: *mut VectorBuiltinFunction,
        properties: *mut VectorStringViewAllocator,
    ) {
        *ret = BuiltinGlobal {
            name,
            type_: JsType::Object,
            constructible: false,
            instance_type: JsType::Object,
            min_args: 0,
            max_args: 0,
            static_methods: VectorBuiltinFunction::new_move(statics),
            static_properties: VectorStringViewAllocator::new_move(properties),
            params: span::<ArgSpec, *const ArgSpec>::new(),
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_9 {
    pub this_: *mut Environment,
}

impl EnvironmentAddTypedModelClosure_9 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        values: *mut VectorStringViewAllocator,
    ) {
        VectorEnumList::push_back_move_move_6(
            &raw mut (*(*this).this_).enums,
            &mut rt::scoped(EnumList { name, values: VectorStringViewAllocator::new_move(values) }).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_10 {
    pub this_: *mut Environment,
}

impl EnvironmentAddTypedModelClosure_10 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, CharTraitsI8>,
        keys: *mut VectorOptionKey,
        min_keys: i32,
    ) {
        VectorOptionsBag::push_back_move_move_6(
            &raw mut (*(*this).this_).options,
            &mut rt::scoped(OptionsBag { name, keys: VectorOptionKey::new_move(keys), min_keys }).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure_11 {
    pub this_: *mut Environment,
    pub sig: *mut EnvironmentAddTypedModelClosure_2,
}

impl EnvironmentAddTypedModelClosure_11 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        path: basic_string_view<i8, CharTraitsI8>,
        member: basic_string_view<i8, CharTraitsI8>,
        prototype: bool,
        result: JsType,
        params: *mut VectorArgSpec,
    ) {
        VectorDiscoveredSignatureEntry::push_back_move_move_2(
            &raw mut (*(*this).this_).discovered_signatures,
            &mut DiscoveredSignatureEntry {
                path,
                member,
                prototype,
                function: EnvironmentAddTypedModelClosure_2::call(
                    (*this).sig,
                    member,
                    result,
                    &mut rt::scoped(VectorArgSpec::new_move(params)).0,
                ),
            },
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnvironmentAddTypedModelClosure {
    pub _empty: u8,
}

impl EnvironmentAddTypedModelClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const BuiltinFunction) -> bool {
        eq(
            (*f).name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reject".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        )
    }
}

impl Call<BuiltinFunction> for EnvironmentAddTypedModelClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, f: *const BuiltinFunction) -> bool {
        EnvironmentAddTypedModelClosure::call(this, f)
    }
}

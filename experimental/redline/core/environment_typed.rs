// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/environment_typed.cc

use crate::experimental::redline::copies::lib::__algorithm::find::find_d83f;
use crate::experimental::redline::copies::lib::__vector::erase::erase_if_BuiltinFunction_61cf;
use crate::experimental::redline::core_::builder::{JsType, js_type};
use crate::experimental::redline::core_::environment::{
    Any, ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, Callback, Enum, EnumList, Environment,
    Environment_DiscoveredSignatureEntry, Index, Instance, Int, Iterable, Length, Of, Opt, OptionKey, Options,
    OptionsBag, Range, Rest, arg_kind,
};
use crate::lib::__iterator::wrap_iter::__Cr_op_eq_T_T_bc68b;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    vector_ArgSpec, vector_BuiltinFunction, vector_BuiltinGlobal, vector_BuiltinType, vector_DiscoveredSignatureEntry,
    vector_EnumList, vector_OptionKey, vector_OptionsBag, vector_string_view,
};
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::initializer_list::{initializer_list, initializer_list_string_view};
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

/// The coarse hint of a typed parameter, for the code that reads
/// BuiltinFunction::args.
pub unsafe fn CoarseType(spec_: *const ArgSpec) -> JsType {
    match (*spec_).kind {
        arg_kind::kAny => return js_type::kUnknown,
        arg_kind::kValue | arg_kind::kInstance => return (*spec_).type_,
        arg_kind::kInteger | arg_kind::kIndex | arg_kind::kLength | arg_kind::kRange => return js_type::kNumber,
        arg_kind::kIterable => return js_type::kArray,
        arg_kind::kCallback => return js_type::kFunction,
        arg_kind::kOptions => return js_type::kObject,
        arg_kind::kEnum => return js_type::kString,
        _ => {}
    }
    js_type::kUnknown
}

impl Environment {
    /// Keeps a parameter list alive as long as the environment.
    pub unsafe fn KeepParams(this: *mut Self, params: *mut vector_ArgSpec) -> __Cr_span_af3c9<ArgSpec, *const ArgSpec> {
        __Cr_deque_04573::<vector_ArgSpec>::push_back_vector_ArgSpec_ref(&raw mut (*this).owned_params_, params);
        __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_T_465_12c53(
            __Cr_deque_04573::<vector_ArgSpec>::__Cr_back_9931f::<21>(&raw mut (*this).owned_params_),
        )
    }

    /// The named string lists and options bags of typed parameters (ArgSpec
    /// kinds kEnum and kOptions), or nullptr for an unknown name.
    pub unsafe fn Enum(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *const EnumList {
        for e in rt::each(
            vector_EnumList::begin_const(&raw const (*this).enums_).__i_,
            vector_EnumList::end_const(&raw const (*this).enums_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*e).name, name) {
                return e;
            }
        }
        std::ptr::null::<EnumList>()
    }

    pub unsafe fn Options(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *const OptionsBag {
        for o in rt::each(
            vector_OptionsBag::begin_const(&raw const (*this).options_).__i_,
            vector_OptionsBag::end_const(&raw const (*this).options_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*o).name, name) {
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
    pub unsafe fn DiscoveredSignature(
        this: *const Self,
        path: basic_string_view<i8, char_traits_i8>,
        member: basic_string_view<i8, char_traits_i8>,
        prototype: bool,
    ) -> *const BuiltinFunction {
        // Explicit entries, and the typed constructors of the model.
        for e in rt::each(
            vector_DiscoveredSignatureEntry::begin_const(&raw const (*this).discovered_signatures_).__i_,
            vector_DiscoveredSignatureEntry::end_const(&raw const (*this).discovered_signatures_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*e).path, path)
                && op_eq_i8_char_traits_i8_1((*e).member, member)
                && (*e).prototype == prototype
            {
                return &raw const (*e).function;
            }
        }
        let g: *const BuiltinGlobal =
            if member.empty() { std::ptr::null::<BuiltinGlobal>() } else { Self::Global(this, path) };
        if g.is_null() {
            return std::ptr::null::<BuiltinFunction>();
        }
        if !prototype {
            for f in rt::each(
                vector_BuiltinFunction::begin_const(&raw const (*g).static_methods).__i_,
                vector_BuiltinFunction::end_const(&raw const (*g).static_methods).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*f).name, member) {
                    return f;
                }
            }
            return std::ptr::null::<BuiltinFunction>();
        }
        let bt = Self::ForType(this, (*g).instance_type);
        if !bt.is_null() {
            for f in rt::each(
                vector_BuiltinFunction::begin_const(&raw const (*bt).methods).__i_,
                vector_BuiltinFunction::end_const(&raw const (*bt).methods).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*f).name, member) {
                    return f;
                }
            }
        }
        std::ptr::null::<BuiltinFunction>()
    }

    /// Adds the typed part of the model (environment_typed.cc): parameter
    /// lists, enums, options bags and the types that the coarse tables lack.
    /// NOLINT(readability/fn_size)
    pub unsafe fn AddTypedModel(this: *mut Self) {
        // --- helpers --------------------------------------------------------------

        // A typed signature. The arity and the coarse hints follow from the
        // parameter list.
        let mut sig = Environment_AddTypedModel_Lambda_120 { this_: this };
        let mut type_of = Environment_AddTypedModel_Lambda_140 { this_: this };
        // Adds methods to a type, or replaces the ones with the same name.
        let methods = Environment_AddTypedModel_Lambda_150 { type_of: &raw mut type_of };
        let mut global = Environment_AddTypedModel_Lambda_173 { this_: this };
        // Adds a constructor or a namespace, or completes an existing one: its
        // parameters and its statics (replaced by name). A typed constructor is
        // also the signature of its discovered path.
        let declare = Environment_AddTypedModel_Lambda_184 { this_: this, global: &raw mut global };
        // A constructible global with a typed constructor.
        let constructor = Environment_AddTypedModel_Lambda_223 { sig: &raw mut sig };
        // A namespace object with typed statics.
        let ns = Environment_AddTypedModel_Lambda_233 { _empty: 0 };
        let enums = Environment_AddTypedModel_Lambda_244 { this_: this };
        let bag = Environment_AddTypedModel_Lambda_248 { this_: this };
        // A signature for a discovered path outside the static model.
        let discovered = Environment_AddTypedModel_Lambda_253 { this_: this, sig: &raw mut sig };
        // --- enumerations and string formats --------------------------------------

        {
            let mut t_2 = rt::room!([basic_string_view<i8, char_traits_i8>; 10]);
            rt::temp!(t_1, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalUnit".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_1.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_2 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"year".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"month".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"week".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"day".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hour".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"minute".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"second".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"millisecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"microsecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"nanosecond".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_2
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 10,
                        },
                    );
                    t_1.live()
                },
            );
        }
        {
            let mut t_4 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_3, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDateUnit".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_3.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_4 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"year".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"month".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"week".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"day".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_4
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_3.live()
                },
            );
        }
        {
            let mut t_6 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_5, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalTimeUnit".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_5.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_6 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hour".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"minute".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"second".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"millisecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"microsecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"nanosecond".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_6
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_5.live()
                },
            );
        }
        {
            let mut t_8 = rt::room!([basic_string_view<i8, char_traits_i8>; 9]);
            rt::temp!(t_7, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalRoundingMode".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_7.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_8 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ceil".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"floor".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"expand".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"trunc".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"halfCeil".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"halfFloor".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"halfExpand".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"halfTrunc".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"halfEven".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_8
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 9,
                        },
                    );
                    t_7.live()
                },
            );
        }
        {
            let mut t_10 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_9, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalOverflow".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_9.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_10 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"constrain".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"reject".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_10
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_9.live()
                },
            );
        }
        {
            let mut t_12 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_11, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDisambiguation".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_11.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_12 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"compatible".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"earlier".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"later".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"reject".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_12
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_11.live()
                },
            );
        }
        {
            let mut t_14 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_13, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalOffset".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_13.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_14 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"prefer".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"use".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ignore".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"reject".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_14
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_13.live()
                },
            );
        }
        {
            let mut t_16 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_15, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalShowCalendar".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_15.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_16 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"auto".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"always".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"never".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"critical".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_16
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_15.live()
                },
            );
        }
        {
            let mut t_18 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_17, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalShowTimeZone".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_17.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_18 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"auto".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"never".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"critical".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_18
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_17.live()
                },
            );
        }
        {
            let mut t_20 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_19, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalShowOffset".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_19.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_20 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"auto".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"never".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_20
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_19.live()
                },
            );
        }
        {
            let mut t_22 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_21, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDirection".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_21.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_22 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"next".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"previous".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_22
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_21.live()
                },
            );
        }
        {
            let mut t_24 = rt::room!([basic_string_view<i8, char_traits_i8>; 16]);
            rt::temp!(t_23, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Calendar".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_23.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_24 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"iso8601".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"gregory".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"japanese".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"buddhist".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"chinese".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"coptic".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"dangi".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ethioaa".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ethiopic".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hebrew".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"indian".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"islamic-civil".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"islamic-tbla".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"islamic-umalqura".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"persian".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"roc".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_24
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 16,
                        },
                    );
                    t_23.live()
                },
            );
        }
        {
            let mut t_26 = rt::room!([basic_string_view<i8, char_traits_i8>; 11]);
            rt::temp!(t_25, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TimeZone".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_25.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_26 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"UTC".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Europe/Paris".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"America/New_York".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Asia/Tokyo".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Asia/Kolkata".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Australia/Lord_Howe".as_ptr(),
                                        __size_: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Pacific/Apia".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"America/Sao_Paulo".as_ptr(),
                                        __size_: 17,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"+05:30".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-08:00".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Etc/GMT+12".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_26
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 11,
                        },
                    );
                    t_25.live()
                },
            );
        }
        {
            let mut t_28 = rt::room!([basic_string_view<i8, char_traits_i8>; 8]);
            rt::temp!(t_27, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainDateString".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_27.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_28 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2020-02-29".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-01-01".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-000001-12-31".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"+275760-09-13".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31[u-ca=hebrew]".as_ptr(),
                                        __size_: 23,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30".as_ptr(),
                                        __size_: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"20240131".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_28
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 8,
                        },
                    );
                    t_27.live()
                },
            );
        }
        {
            let mut t_30 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_29, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainTimeString".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_29.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_30 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"10:20:30".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"00:00".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"23:59:59.999999999".as_ptr(),
                                        __size_: 18,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"T12:00".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"12:34:56.789".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_30
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_29.live()
                },
            );
        }
        {
            let mut t_32 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_31, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainDateTimeString".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_31.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_32 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30".as_ptr(),
                                        __size_: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-01-01T00:00".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2020-02-29T23:59:59.5".as_ptr(),
                                        __size_: 21,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-03-10T02:30:00[u-ca=japanese]".as_ptr(),
                                        __size_: 34,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_32
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_31.live()
                },
            );
        }
        {
            let mut t_34 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_33, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainYearMonthString".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_33.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_34 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-12".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-02-29".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"+275760-09".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_34
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_33.live()
                },
            );
        }
        {
            let mut t_36 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_35, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"PlainMonthDayString".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_35.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_36 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"01-31".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"--02-29".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"12-25".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-07-04".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_36
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_35.live()
                },
            );
        }
        {
            let mut t_38 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_37, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"InstantString".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_37.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_38 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-01-01T00:00:00Z".as_ptr(),
                                        __size_: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30.123Z".as_ptr(),
                                        __size_: 24,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30+01:00".as_ptr(),
                                        __size_: 25,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-271821-04-20T00:00Z".as_ptr(),
                                        __size_: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2020-02-29T23:59:59.999999999Z".as_ptr(),
                                        __size_: 30,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_38
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_37.live()
                },
            );
        }
        {
            let mut t_40 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_39, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ZonedDateTimeString".as_ptr(),
                    __size_: 19,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_39.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_40 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30+01:00[Europe/Paris]".as_ptr(),
                                        __size_: 39,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-01-01T00:00Z[UTC]".as_ptr(),
                                        __size_: 22,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-03-31T03:30:00+02:00[Europe/Paris]".as_ptr(),
                                        __size_: 39,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-11-03T01:30:00-04:00[America/New_York]".as_ptr(),
                                        __size_: 43,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30[Asia/Tokyo][u-ca=japanese]".as_ptr(),
                                        __size_: 46,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_40
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_39.live()
                },
            );
        }
        // Days and smaller units only: a duration with years, months or weeks
        // needs a relativeTo option in compare, round and total.
        {
            let mut t_42 = rt::room!([basic_string_view<i8, char_traits_i8>; 8]);
            rt::temp!(t_41, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"DurationString".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_41.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_42 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"P1Y2M3DT4H5M6S".as_ptr(),
                                        __size_: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"PT0S".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-P1D".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"PT1.5H".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"P3DT4H".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"PT36H".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"PT0.000000001S".as_ptr(),
                                        __size_: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-PT2M30S".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_42
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 8,
                        },
                    );
                    t_41.live()
                },
            );
        }
        {
            let mut t_44 = rt::room!([basic_string_view<i8, char_traits_i8>; 12]);
            rt::temp!(t_43, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Locale".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_43.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_44 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"en".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"en-US".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"de-DE".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ja-JP-u-ca-japanese".as_ptr(),
                                        __size_: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ar-EG".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"zh-Hant-TW".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"fr-CA".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"he-IL".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"th-TH-u-nu-thai".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"und".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"sr-Latn-RS".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"tr".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_44
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 12,
                        },
                    );
                    t_43.live()
                },
            );
        }
        {
            let mut t_46 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_45, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"LocaleLanguage".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_45.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_46 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"en".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"de".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ja".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"zh".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ar".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"tr".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_46
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_45.live()
                },
            );
        }
        {
            let mut t_48 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_47, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"LocaleScript".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_47.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_48 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Latn".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Cyrl".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Hant".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Arab".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_48
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_47.live()
                },
            );
        }
        {
            let mut t_50 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_49, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"LocaleRegion".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_49.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_50 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"US".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"DE".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"JP".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"419".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"BR".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_50
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_49.live()
                },
            );
        }
        {
            let mut t_52 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_51, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"LocaleHourCycle".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_51.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_52 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"h11".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"h12".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"h23".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"h24".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_52
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_51.live()
                },
            );
        }
        {
            let mut t_54 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_53, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"LocaleCaseFirst".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_53.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_54 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"upper".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"lower".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"false".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_54
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_53.live()
                },
            );
        }
        {
            let mut t_56 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_55, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"NumberingSystem".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_55.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_56 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"latn".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"arab".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"thai".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hanidec".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"deva".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"beng".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_56
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_55.live()
                },
            );
        }
        {
            let mut t_58 = rt::room!([basic_string_view<i8, char_traits_i8>; 5]);
            rt::temp!(t_57, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Collation".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_57.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_58 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"standard".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"phonebk".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"pinyin".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"emoji".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"eor".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_58
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 5,
                        },
                    );
                    t_57.live()
                },
            );
        }
        {
            let mut t_60 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_59, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"NormalizationForm".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_59.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_60 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"NFC".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"NFD".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"NFKC".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"NFKD".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_60
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_59.live()
                },
            );
        }
        {
            let mut t_62 = rt::room!([basic_string_view<i8, char_traits_i8>; 10]);
            rt::temp!(t_61, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Base64String".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_61.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_62 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: rt::EMPTY.as_ptr(),
                                        __size_: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"AA==".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"SGVsbG8=".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"SGVsbG8".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Zm9vYmFy".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"_-8".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"AQID".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"////".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"YWJj ZGVm".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"QQ".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_62
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 10,
                        },
                    );
                    t_61.live()
                },
            );
        }
        {
            let mut t_64 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_63, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"HexString".as_ptr(),
                    __size_: 9,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_63.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_64 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: rt::EMPTY.as_ptr(),
                                        __size_: 0,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"00".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"deadbeef".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"0aFF".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"0123456789abcdef".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"ff00ff00ff00".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_64
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_63.live()
                },
            );
        }
        {
            let mut t_66 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_65, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Base64Alphabet".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_65.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_66 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"base64".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"base64url".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_66
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_65.live()
                },
            );
        }
        {
            let mut t_68 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_67, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Base64LastChunk".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_67.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_68 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"loose".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"strict".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"stop-before-partial".as_ptr(),
                                        __size_: 19,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_68
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_67.live()
                },
            );
        }
        {
            let mut t_70 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_69, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"DateString".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_69.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_70 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-01-31T10:20:30Z".as_ptr(),
                                        __size_: 20,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Tue Mar 01 2022".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1970-01-01T00:00:00.000+01:00".as_ptr(),
                                        __size_: 29,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"December 17, 1995 03:24:00".as_ptr(),
                                        __size_: 26,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"2024-02-30".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_70
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_69.live()
                },
            );
        }
        {
            let mut t_72 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_71, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"IteratorZipMode".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_71.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_72 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"shortest".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"longest".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"strict".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_72
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_71.live()
                },
            );
        }
        // --- options bags ---------------------------------------------------------

        // Fuzzilli: jsTemporalRoundTo, jsTemporalToStringSettings and the other
        // settings objects (JavaScriptEnvironment.swift, the OptionsBag section).
        {
            let mut t_74 = rt::room!([OptionKey; 3]);
            rt::temp!(t_73, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalRoundTo".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_73.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_74 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"smallestUnit".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalTimeUnit".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingMode".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalRoundingMode".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingIncrement".as_ptr(),
                                            __size_: 17,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 1),
                                        required: false,
                                    },
                                ];
                                &raw const t_74
                            } as *const OptionKey,
                            __size_: 3,
                        },
                    );
                    t_73.live()
                },
                1,
            );
        }
        {
            let mut t_76 = rt::room!([OptionKey; 3]);
            rt::temp!(t_75, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDurationRound".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_75.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_76 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"largestUnit".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalTimeUnit".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"smallestUnit".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalTimeUnit".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingMode".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalRoundingMode".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_76
                            } as *const OptionKey,
                            __size_: 3,
                        },
                    );
                    t_75.live()
                },
                1,
            );
        }
        {
            let mut t_78 = rt::room!([OptionKey; 1]);
            rt::temp!(t_77, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDurationTotal".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_77.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_78 = [OptionKey {
                                    key: basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"unit".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"TemporalTimeUnit".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t_78
                            } as *const OptionKey,
                            __size_: 1,
                        },
                    );
                    t_77.live()
                },
                1,
            );
        }
        {
            let mut t_80 = rt::room!([OptionKey; 2]);
            rt::temp!(t_79, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDifference".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_79.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_80 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"largestUnit".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalTimeUnit".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingMode".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalRoundingMode".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_80
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_79.live()
                },
                0,
            );
        }
        {
            let mut t_82 = rt::room!([OptionKey; 2]);
            rt::temp!(t_81, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDateDifference".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_81.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_82 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"largestUnit".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalDateUnit".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingMode".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalRoundingMode".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_82
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_81.live()
                },
                0,
            );
        }
        {
            let mut t_84 = rt::room!([OptionKey; 3]);
            rt::temp!(t_83, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalToString".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_83.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_84 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"fractionalSecondDigits".as_ptr(),
                                            __size_: 22,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 9),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"roundingMode".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalRoundingMode".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"calendarName".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalShowCalendar".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_84
                            } as *const OptionKey,
                            __size_: 3,
                        },
                    );
                    t_83.live()
                },
                0,
            );
        }
        {
            let mut t_86 = rt::room!([OptionKey; 4]);
            rt::temp!(t_85, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalZonedToString".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_85.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_86 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"fractionalSecondDigits".as_ptr(),
                                            __size_: 22,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 9),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"calendarName".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalShowCalendar".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"timeZoneName".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalShowTimeZone".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"offset".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalShowOffset".as_ptr(),
                                            __size_: 18,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_86
                            } as *const OptionKey,
                            __size_: 4,
                        },
                    );
                    t_85.live()
                },
                0,
            );
        }
        {
            let mut t_88 = rt::room!([OptionKey; 1]);
            rt::temp!(t_87, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalOverflowOptions".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_87.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_88 = [OptionKey {
                                    key: basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"overflow".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"TemporalOverflow".as_ptr(),
                                        __size_: 16,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t_88
                            } as *const OptionKey,
                            __size_: 1,
                        },
                    );
                    t_87.live()
                },
                0,
            );
        }
        {
            let mut t_90 = rt::room!([OptionKey; 3]);
            rt::temp!(t_89, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalZonedOptions".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_89.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_90 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"disambiguation".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalDisambiguation".as_ptr(),
                                            __size_: 22,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"offset".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalOffset".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"overflow".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TemporalOverflow".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_90
                            } as *const OptionKey,
                            __size_: 3,
                        },
                    );
                    t_89.live()
                },
                0,
            );
        }
        {
            let mut t_92 = rt::room!([OptionKey; 10]);
            rt::temp!(t_91, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDurationLike".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_91.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_92 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"years".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 3),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"months".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 14),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"weeks".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 5),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"days".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 40),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hours".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 30),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"minutes".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"seconds".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"milliseconds".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"microseconds".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"nanoseconds".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 1500),
                                        required: false,
                                    },
                                ];
                                &raw const t_92
                            } as *const OptionKey,
                            __size_: 10,
                        },
                    );
                    t_91.live()
                },
                1,
            );
        }
        {
            let mut t_94 = rt::room!([OptionKey; 5]);
            rt::temp!(t_93, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalTimeDurationLike".as_ptr(),
                    __size_: 24,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_93.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_94 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hours".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 30),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"minutes".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"seconds".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 90),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"milliseconds".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 1500),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"nanoseconds".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 1500),
                                        required: false,
                                    },
                                ];
                                &raw const t_94
                            } as *const OptionKey,
                            __size_: 5,
                        },
                    );
                    t_93.live()
                },
                1,
            );
        }
        {
            let mut t_96 = rt::room!([OptionKey; 4]);
            rt::temp!(t_95, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDateLike".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_95.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_96 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"year".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"day".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"calendar".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Calendar".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_96
                            } as *const OptionKey,
                            __size_: 4,
                        },
                    );
                    t_95.live()
                },
                3,
            );
        }
        {
            let mut t_98 = rt::room!([OptionKey; 3]);
            rt::temp!(t_97, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDateFields".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_97.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_98 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"year".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"day".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 31),
                                        required: false,
                                    },
                                ];
                                &raw const t_98
                            } as *const OptionKey,
                            __size_: 3,
                        },
                    );
                    t_97.live()
                },
                1,
            );
        }
        {
            let mut t_100 = rt::room!([OptionKey; 5]);
            rt::temp!(t_99, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalTimeLike".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_99.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_100 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hour".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"minute".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"second".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"millisecond".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 999),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"nanosecond".as_ptr(),
                                            __size_: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 999),
                                        required: false,
                                    },
                                ];
                                &raw const t_100
                            } as *const OptionKey,
                            __size_: 5,
                        },
                    );
                    t_99.live()
                },
                1,
            );
        }
        {
            let mut t_102 = rt::room!([OptionKey; 6]);
            rt::temp!(t_101, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalDateTimeLike".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_101.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_102 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"year".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"day".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hour".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"minute".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 59),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"second".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 59),
                                        required: false,
                                    },
                                ];
                                &raw const t_102
                            } as *const OptionKey,
                            __size_: 6,
                        },
                    );
                    t_101.live()
                },
                3,
            );
        }
        {
            let mut t_104 = rt::room!([OptionKey; 2]);
            rt::temp!(t_103, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalYearMonthLike".as_ptr(),
                    __size_: 21,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_103.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_104 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"year".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                ];
                                &raw const t_104
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_103.live()
                },
                2,
            );
        }
        {
            let mut t_106 = rt::room!([OptionKey; 2]);
            rt::temp!(t_105, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalYearMonthDurationLike".as_ptr(),
                    __size_: 29,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_105.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_106 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"years".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 3),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"months".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 14),
                                        required: false,
                                    },
                                ];
                                &raw const t_106
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_105.live()
                },
                1,
            );
        }
        {
            let mut t_108 = rt::room!([OptionKey; 2]);
            rt::temp!(t_107, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalMonthDayLike".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_107.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_108 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"day".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 28),
                                        required: false,
                                    },
                                ];
                                &raw const t_108
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_107.live()
                },
                2,
            );
        }
        {
            let mut t_110 = rt::room!([OptionKey; 5]);
            rt::temp!(t_109, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalZonedLike".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_109.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_110 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"year".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1900, 2100),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"month".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 12),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"day".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(1, 28),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hour".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Range(0, 23),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"timeZone".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TimeZone".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_110
                            } as *const OptionKey,
                            __size_: 5,
                        },
                    );
                    t_109.live()
                },
                5,
            );
        }
        {
            let mut t_112 = rt::room!([OptionKey; 2]);
            rt::temp!(t_111, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"TemporalToZonedOptions".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_111.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_112 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"timeZone".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"TimeZone".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"plainTime".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"PlainTimeString".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_112
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_111.live()
                },
                1,
            );
        }
        {
            let mut t_114 = rt::room!([OptionKey; 9]);
            rt::temp!(t_113, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"IntlLocaleOptions".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_113.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_114 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"language".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"LocaleLanguage".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"script".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"LocaleScript".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"region".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"LocaleRegion".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"calendar".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Calendar".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"collation".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Collation".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"hourCycle".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"LocaleHourCycle".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"caseFirst".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"LocaleCaseFirst".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"numeric".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Of(js_type::kBoolean),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"numberingSystem".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"NumberingSystem".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_114
                            } as *const OptionKey,
                            __size_: 9,
                        },
                    );
                    t_113.live()
                },
                0,
            );
        }
        {
            let mut t_116 = rt::room!([OptionKey; 2]);
            rt::temp!(t_115, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ToBase64Options".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_115.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_116 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"alphabet".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Base64Alphabet".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"omitPadding".as_ptr(),
                                            __size_: 11,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Of(js_type::kBoolean),
                                        required: false,
                                    },
                                ];
                                &raw const t_116
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_115.live()
                },
                0,
            );
        }
        {
            let mut t_118 = rt::room!([OptionKey; 2]);
            rt::temp!(t_117, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"FromBase64Options".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_117.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_118 = [
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"alphabet".as_ptr(),
                                            __size_: 8,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Base64Alphabet".as_ptr(),
                                            __size_: 14,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                    OptionKey {
                                        key: basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"lastChunkHandling".as_ptr(),
                                            __size_: 17,
                                            _of: std::marker::PhantomData,
                                        },
                                        value: Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Base64LastChunk".as_ptr(),
                                            __size_: 15,
                                            _of: std::marker::PhantomData,
                                        }),
                                        required: false,
                                    },
                                ];
                                &raw const t_118
                            } as *const OptionKey,
                            __size_: 2,
                        },
                    );
                    t_117.live()
                },
                0,
            );
        }
        {
            let mut t_120 = rt::room!([OptionKey; 1]);
            rt::temp!(t_119, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"BufferOptions".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_119.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_120 = [OptionKey {
                                    key: basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"maxByteLength".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: Range(64, 256),
                                    required: false,
                                }];
                                &raw const t_120
                            } as *const OptionKey,
                            __size_: 1,
                        },
                    );
                    t_119.live()
                },
                1,
            );
        }
        {
            let mut t_122 = rt::room!([OptionKey; 1]);
            rt::temp!(t_121, vector_OptionKey);
            Environment_AddTypedModel_Lambda_248::call(
                &raw const bag,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"IteratorZipOptions".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                        t_121.p(),
                        initializer_list::<OptionKey> {
                            __begin_: {
                                t_122 = [OptionKey {
                                    key: basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"mode".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    value: Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"IteratorZipMode".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    }),
                                    required: false,
                                }];
                                &raw const t_122
                            } as *const OptionKey,
                            __size_: 1,
                        },
                    );
                    t_121.live()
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
            let mut list = vector_BuiltinFunction::new();
            let _list = rt::guard(&raw mut list);
            for i in 0..size_of::<[*const i8; 11]>() / size_of::<*const i8>() {
                let big = i >= 9;
                let byte = i < 2;
                {
                    let mut t_124 = rt::room!([ArgSpec; 1]);
                    let mut t_125 = rt::room!([ArgSpec; 2]);
                    rt::temp!(t_123, vector_ArgSpec);
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                                *(Environment_AddTypedModel_kGet.p() as *const *const i8).add(i),
                            ),
                            if big { js_type::kBigInt } else { js_type::kNumber },
                            {
                                if byte {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_123.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_124 = [Range(0, 4)];
                                                &raw const t_124
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                } else {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_123.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_125 = [Range(0, 4), Opt(Of(js_type::kBoolean))];
                                                &raw const t_125
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                }
                                t_123.live()
                            },
                        ),
                    );
                }
                let value: ArgSpec = if big { Of(js_type::kBigInt) } else { Of(js_type::kNumber) };
                {
                    let mut t_127 = rt::room!([ArgSpec; 2]);
                    let mut t_128 = rt::room!([ArgSpec; 3]);
                    rt::temp!(t_126, vector_ArgSpec);
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(
                                *(Environment_AddTypedModel_kSet.p() as *const *const i8).add(i),
                            ),
                            js_type::kNullish,
                            {
                                if byte {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_126.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_127 = [Range(0, 4), value];
                                                &raw const t_127
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                } else {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_126.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_128 = [Range(0, 4), value, Opt(Of(js_type::kBoolean))];
                                                &raw const t_128
                                            } as *const ArgSpec,
                                            __size_: 3,
                                        },
                                    );
                                }
                                t_126.live()
                            },
                        ),
                    );
                }
            }
            {
                rt::temp!(t_130, vector_BuiltinFunction);
                let mut t_131 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
                rt::temp!(t_129, vector_string_view);
                *t_130.p() = vector_BuiltinFunction::__Cr_new_T_8c437(&raw mut list);
                Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kDataView, t_130.live(), {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_129.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_131 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"buffer".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"byteLength".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"byteOffset".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_131
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_129.live()
                });
            }
            {
                let mut t_134 = rt::room!([ArgSpec; 2]);
                rt::temp!(t_133, vector_ArgSpec);
                rt::temp!(t_135, vector_BuiltinFunction);
                rt::temp!(t_132, BuiltinGlobal);
                Environment_AddTypedModel_Lambda_223::call(
                    t_132.p(),
                    &raw const constructor,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"DataView".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kDataView,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_133.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_134 = [Instance(js_type::kArrayBuffer), Opt(Range(0, 4))];
                                    &raw const t_134
                                } as *const ArgSpec,
                                __size_: 2,
                            },
                        );
                        t_133.live()
                    },
                    {
                        *t_135.p() = vector_BuiltinFunction::new();
                        t_135.live()
                    },
                );
                Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_132.live());
            }
        }
        // --- ArrayBuffer and SharedArrayBuffer
        // --------------------------------------

        // Fuzzilli: jsArrayBuffers, jsSharedArrayBuffers. resize and grow need a
        // resizable buffer: the ResizableBuffer generators call them.
        {
            let mut t_142 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_137, vector_ArgSpec);
            let mut t_143 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_138, vector_ArgSpec);
            let mut t_144 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_139, vector_ArgSpec);
            let mut t_145 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_140, vector_ArgSpec);
            let mut t_146 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_141, vector_ArgSpec);
            let mut t_147 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_136, vector_BuiltinFunction);
            rt::temp!(t_148, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_136.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_147 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"slice".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArrayBuffer,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_137.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_142 = [Opt(Index()), Opt(Index())];
                                                &raw const t_142
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_137.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"transfer".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArrayBuffer,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_138.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_143 = [Opt(Length())];
                                                &raw const t_143
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_138.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"transferToFixedLength".as_ptr(),
                                    __size_: 21,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArrayBuffer,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_139.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_144 = [Opt(Length())];
                                                &raw const t_144
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_139.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"sliceToImmutable".as_ptr(),
                                    __size_: 16,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArrayBuffer,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_140.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_145 = [Opt(Index()), Opt(Index())];
                                                &raw const t_145
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_140.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"transferToImmutable".as_ptr(),
                                    __size_: 19,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArrayBuffer,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_141.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_146 = [Opt(Length())];
                                                &raw const t_146
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_141.live()
                                },
                            ),
                        ];
                        &raw const t_147
                    } as *const BuiltinFunction,
                    __size_: 5,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kArrayBuffer, t_136.live(), {
                *t_148.p() = vector_string_view::new();
                t_148.live()
            });
        }
        {
            let mut t_152 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_150, vector_ArgSpec);
            let mut t_153 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_149, vector_BuiltinFunction);
            let mut t_154 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_151, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_149.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_153 = [Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"slice".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            js_type::kSharedArrayBuffer,
                            {
                                vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                    t_150.p(),
                                    initializer_list::<ArgSpec> {
                                        __begin_: {
                                            t_152 = [Opt(Index()), Opt(Index())];
                                            &raw const t_152
                                        } as *const ArgSpec,
                                        __size_: 2,
                                    },
                                );
                                t_150.live()
                            },
                        )];
                        &raw const t_153
                    } as *const BuiltinFunction,
                    __size_: 1,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kSharedArrayBuffer,
                t_149.live(),
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_151.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_154 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"byteLength".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"maxByteLength".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"growable".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_154
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_151.live()
                },
            );
        }
        {
            let mut t_159 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_156, vector_ArgSpec);
            let mut t_160 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_158, vector_ArgSpec);
            let mut t_161 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_157, vector_BuiltinFunction);
            rt::temp!(t_155, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_155.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"ArrayBuffer".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                js_type::kArrayBuffer,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_156.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_159 = [
                                    Range(16, 64),
                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"BufferOptions".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_159
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_156.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_157.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_161 = [Environment_AddTypedModel_Lambda_120::call(
                                    &raw const sig,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"isView".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    js_type::kBoolean,
                                    {
                                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                            t_158.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin_: {
                                                    t_160 = [Any()];
                                                    &raw const t_160
                                                }
                                                    as *const ArgSpec,
                                                __size_: 1,
                                            },
                                        );
                                        t_158.live()
                                    },
                                )];
                                &raw const t_161
                            } as *const BuiltinFunction,
                            __size_: 1,
                        },
                    );
                    t_157.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_155.live());
        }
        {
            let mut t_164 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_163, vector_ArgSpec);
            rt::temp!(t_165, vector_BuiltinFunction);
            rt::temp!(t_162, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_162.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"SharedArrayBuffer".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                js_type::kSharedArrayBuffer,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_163.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_164 = [
                                    Range(16, 64),
                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"BufferOptions".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_164
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_163.live()
                },
                {
                    *t_165.p() = vector_BuiltinFunction::new();
                    t_165.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_162.live());
        }
        // --- Atomics (row 10)
        // -------------------------------------------------------

        // Fuzzilli: jsAtomicsObject. The array is a new Int32Array or a visible
        // typed array, so that most calls are valid.
        {
            let mut list = vector_BuiltinFunction::new();
            let _list_2 = rt::guard(&raw mut list);
            {
                rt::local!(t_166, [*const i8; 7]);
                *(t_166 as *mut *const i8) = c"add".as_ptr();
                *(t_166 as *mut *const i8).add(1) = c"and".as_ptr();
                *(t_166 as *mut *const i8).add(2) = c"exchange".as_ptr();
                *(t_166 as *mut *const i8).add(3) = c"or".as_ptr();
                *(t_166 as *mut *const i8).add(4) = c"store".as_ptr();
                *(t_166 as *mut *const i8).add(5) = c"sub".as_ptr();
                *(t_166 as *mut *const i8).add(6) = c"xor".as_ptr();
                let range_1 = initializer_list::<*const i8> { __begin_: t_166 as *const *const i8, __size_: 7 };
                for op in rt::values(range_1.begin(), range_1.end()) {
                    {
                        let mut t_168 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_167, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(op),
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_167.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_168 =
                                                    [Instance(js_type::kTypedArray), Range(0, 3), Of(js_type::kNumber)];
                                                &raw const t_168
                                            } as *const ArgSpec,
                                            __size_: 3,
                                        },
                                    );
                                    t_167.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t_170 = rt::room!([ArgSpec; 2]);
                rt::temp!(t_169, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"load".as_ptr(),
                            __size_: 4,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kNumber,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_169.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_170 = [Instance(js_type::kTypedArray), Range(0, 3)];
                                        &raw const t_170
                                    } as *const ArgSpec,
                                    __size_: 2,
                                },
                            );
                            t_169.live()
                        },
                    ),
                );
            }
            {
                let mut t_172 = rt::room!([ArgSpec; 4]);
                rt::temp!(t_171, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"compareExchange".as_ptr(),
                            __size_: 15,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kNumber,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_171.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_172 = [
                                            Instance(js_type::kTypedArray),
                                            Range(0, 3),
                                            Of(js_type::kNumber),
                                            Of(js_type::kNumber),
                                        ];
                                        &raw const t_172
                                    } as *const ArgSpec,
                                    __size_: 4,
                                },
                            );
                            t_171.live()
                        },
                    ),
                );
            }
            {
                let mut t_174 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_173, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"isLockFree".as_ptr(),
                            __size_: 10,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kBoolean,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_173.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_174 = [Range(1, 8)];
                                        &raw const t_174
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_173.live()
                        },
                    ),
                );
            }
            {
                rt::temp!(t_176, vector_BuiltinFunction);
                rt::temp!(t_177, vector_string_view);
                rt::temp!(t_175, BuiltinGlobal);
                Environment_AddTypedModel_Lambda_233::call(
                    t_175.p(),
                    &raw const ns,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Atomics".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    {
                        *t_176.p() = vector_BuiltinFunction::__Cr_new_T_8c437(&raw mut list);
                        t_176.live()
                    },
                    {
                        *t_177.p() = vector_string_view::new();
                        t_177.live()
                    },
                );
                Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_175.live());
            }
        }
        // --- Map, Set and the weak collections (row 6) -----------------------------

        // Fuzzilli: jsMaps, jsSets, jsWeakMaps, jsWeakSets, jsWeakRefs and
        // jsFinalizationRegistrys.
        {
            let mut t_182 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_179, vector_ArgSpec);
            let mut t_183 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_180, vector_ArgSpec);
            let mut t_184 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_181, vector_ArgSpec);
            rt::temp!(t_185, vector_ArgSpec);
            rt::temp!(t_186, vector_ArgSpec);
            rt::temp!(t_187, vector_ArgSpec);
            let mut t_188 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_178, vector_BuiltinFunction);
            rt::temp!(t_189, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_178.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_188 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"forEach".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_179.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_182 = [Callback(3), Opt(Any())];
                                                &raw const t_182
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_179.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"getOrInsert".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_180.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_183 = [Any(), Any()];
                                                &raw const t_183
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_180.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"getOrInsertComputed".as_ptr(),
                                    __size_: 19,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_181.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_184 = [Any(), Callback(1)];
                                                &raw const t_184
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_181.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"keys".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_185.p() = vector_ArgSpec::new();
                                    t_185.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"values".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_186.p() = vector_ArgSpec::new();
                                    t_186.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"entries".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_187.p() = vector_ArgSpec::new();
                                    t_187.live()
                                },
                            ),
                        ];
                        &raw const t_188
                    } as *const BuiltinFunction,
                    __size_: 6,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kMap, t_178.live(), {
                *t_189.p() = vector_string_view::new();
                t_189.live()
            });
        }
        {
            let mut t_199 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_191, vector_ArgSpec);
            let mut t_200 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_192, vector_ArgSpec);
            let mut t_201 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_193, vector_ArgSpec);
            let mut t_202 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_194, vector_ArgSpec);
            let mut t_203 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_195, vector_ArgSpec);
            let mut t_204 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_196, vector_ArgSpec);
            let mut t_205 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_197, vector_ArgSpec);
            let mut t_206 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_198, vector_ArgSpec);
            rt::temp!(t_207, vector_ArgSpec);
            rt::temp!(t_208, vector_ArgSpec);
            rt::temp!(t_209, vector_ArgSpec);
            let mut t_210 = rt::room!([BuiltinFunction; 11]);
            rt::temp!(t_190, vector_BuiltinFunction);
            rt::temp!(t_211, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_190.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_210 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"union".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kSet,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_191.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_199 = [Instance(js_type::kSet)];
                                                &raw const t_199
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_191.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"intersection".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kSet,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_192.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_200 = [Instance(js_type::kSet)];
                                                &raw const t_200
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_192.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"difference".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kSet,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_193.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_201 = [Instance(js_type::kSet)];
                                                &raw const t_201
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_193.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"symmetricDifference".as_ptr(),
                                    __size_: 19,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kSet,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_194.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_202 = [Instance(js_type::kSet)];
                                                &raw const t_202
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_194.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"isSubsetOf".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_195.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_203 = [Instance(js_type::kSet)];
                                                &raw const t_203
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_195.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"isSupersetOf".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_196.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_204 = [Instance(js_type::kSet)];
                                                &raw const t_204
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_196.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"isDisjointFrom".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_197.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_205 = [Instance(js_type::kSet)];
                                                &raw const t_205
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_197.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"forEach".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_198.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_206 = [Callback(3), Opt(Any())];
                                                &raw const t_206
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_198.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"keys".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_207.p() = vector_ArgSpec::new();
                                    t_207.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"values".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_208.p() = vector_ArgSpec::new();
                                    t_208.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"entries".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_209.p() = vector_ArgSpec::new();
                                    t_209.live()
                                },
                            ),
                        ];
                        &raw const t_210
                    } as *const BuiltinFunction,
                    __size_: 11,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kSet, t_190.live(), {
                *t_211.p() = vector_string_view::new();
                t_211.live()
            });
        }
        {
            let mut t_216 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_213, vector_ArgSpec);
            let mut t_217 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_215, vector_ArgSpec);
            let mut t_218 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_214, vector_BuiltinFunction);
            rt::temp!(t_212, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_212.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Map".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                js_type::kMap,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_213.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_216 = [Opt(Iterable(js_type::kArray))];
                                &raw const t_216
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_213.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_214.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_218 = [Environment_AddTypedModel_Lambda_120::call(
                                    &raw const sig,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"groupBy".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    js_type::kMap,
                                    {
                                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                            t_215.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin_: {
                                                    t_217 = [Iterable(js_type::kUnknown), Callback(2)];
                                                    &raw const t_217
                                                }
                                                    as *const ArgSpec,
                                                __size_: 2,
                                            },
                                        );
                                        t_215.live()
                                    },
                                )];
                                &raw const t_218
                            } as *const BuiltinFunction,
                            __size_: 1,
                        },
                    );
                    t_214.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_212.live());
        }
        {
            let mut t_221 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_220, vector_ArgSpec);
            rt::temp!(t_222, vector_BuiltinFunction);
            rt::temp!(t_219, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_219.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Set".as_ptr(),
                    __size_: 3,
                    _of: std::marker::PhantomData,
                },
                js_type::kSet,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_220.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_221 = [Opt(Iterable(js_type::kUnknown))];
                                &raw const t_221
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_220.live()
                },
                {
                    *t_222.p() = vector_BuiltinFunction::new();
                    t_222.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_219.live());
        }
        // Keys of the weak collections are objects or non-registered symbols.
        {
            let mut t_230 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_224, vector_ArgSpec);
            let mut t_231 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_225, vector_ArgSpec);
            let mut t_232 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_226, vector_ArgSpec);
            let mut t_233 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_227, vector_ArgSpec);
            let mut t_234 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_228, vector_ArgSpec);
            let mut t_235 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_229, vector_ArgSpec);
            let mut t_236 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_223, vector_BuiltinFunction);
            rt::temp!(t_237, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_223.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_236 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"get".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_224.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_230 = [Of(js_type::kObject)];
                                                &raw const t_230
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_224.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"set".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kWeakMap,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_225.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_231 = [Of(js_type::kObject), Any()];
                                                &raw const t_231
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_225.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"has".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_226.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_232 = [Of(js_type::kObject)];
                                                &raw const t_232
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_226.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"delete".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_227.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_233 = [Of(js_type::kObject)];
                                                &raw const t_233
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_227.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"getOrInsert".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_228.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_234 = [Of(js_type::kObject), Any()];
                                                &raw const t_234
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_228.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"getOrInsertComputed".as_ptr(),
                                    __size_: 19,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_229.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_235 = [Of(js_type::kObject), Callback(1)];
                                                &raw const t_235
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_229.live()
                                },
                            ),
                        ];
                        &raw const t_236
                    } as *const BuiltinFunction,
                    __size_: 6,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kWeakMap, t_223.live(), {
                *t_237.p() = vector_string_view::new();
                t_237.live()
            });
        }
        {
            let mut t_242 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_239, vector_ArgSpec);
            let mut t_243 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_240, vector_ArgSpec);
            let mut t_244 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_241, vector_ArgSpec);
            let mut t_245 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_238, vector_BuiltinFunction);
            rt::temp!(t_246, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_238.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_245 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kWeakSet,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_239.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_242 = [Of(js_type::kObject)];
                                                &raw const t_242
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_239.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"has".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_240.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_243 = [Of(js_type::kObject)];
                                                &raw const t_243
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_240.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"delete".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_241.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_244 = [Of(js_type::kObject)];
                                                &raw const t_244
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_241.live()
                                },
                            ),
                        ];
                        &raw const t_245
                    } as *const BuiltinFunction,
                    __size_: 3,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kWeakSet, t_238.live(), {
                *t_246.p() = vector_string_view::new();
                t_246.live()
            });
        }
        {
            rt::temp!(t_248, vector_ArgSpec);
            let mut t_249 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_247, vector_BuiltinFunction);
            rt::temp!(t_250, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_247.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_249 = [Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"deref".as_ptr(),
                                __size_: 5,
                                _of: std::marker::PhantomData,
                            },
                            js_type::kUnknown,
                            {
                                *t_248.p() = vector_ArgSpec::new();
                                t_248.live()
                            },
                        )];
                        &raw const t_249
                    } as *const BuiltinFunction,
                    __size_: 1,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kWeakRef, t_247.live(), {
                *t_250.p() = vector_string_view::new();
                t_250.live()
            });
        }
        {
            let mut t_254 = rt::room!([ArgSpec; 3]);
            rt::temp!(t_252, vector_ArgSpec);
            let mut t_255 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_253, vector_ArgSpec);
            let mut t_256 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_251, vector_BuiltinFunction);
            rt::temp!(t_257, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_251.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_256 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"register".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_252.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_254 = [Of(js_type::kObject), Any(), Opt(Of(js_type::kObject))];
                                                &raw const t_254
                                            } as *const ArgSpec,
                                            __size_: 3,
                                        },
                                    );
                                    t_252.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"unregister".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_253.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_255 = [Of(js_type::kObject)];
                                                &raw const t_255
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_253.live()
                                },
                            ),
                        ];
                        &raw const t_256
                    } as *const BuiltinFunction,
                    __size_: 2,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kFinalizationRegistry,
                t_251.live(),
                {
                    *t_257.p() = vector_string_view::new();
                    t_257.live()
                },
            );
        }
        {
            rt::temp!(t_259, vector_ArgSpec);
            rt::temp!(t_260, vector_BuiltinFunction);
            rt::temp!(t_258, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_258.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WeakMap".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                js_type::kWeakMap,
                {
                    *t_259.p() = vector_ArgSpec::new();
                    t_259.live()
                },
                {
                    *t_260.p() = vector_BuiltinFunction::new();
                    t_260.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_258.live());
        }
        {
            rt::temp!(t_262, vector_ArgSpec);
            rt::temp!(t_263, vector_BuiltinFunction);
            rt::temp!(t_261, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_261.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WeakSet".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                js_type::kWeakSet,
                {
                    *t_262.p() = vector_ArgSpec::new();
                    t_262.live()
                },
                {
                    *t_263.p() = vector_BuiltinFunction::new();
                    t_263.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_261.live());
        }
        {
            let mut t_266 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_265, vector_ArgSpec);
            rt::temp!(t_267, vector_BuiltinFunction);
            rt::temp!(t_264, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_264.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WeakRef".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                js_type::kWeakRef,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_265.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_266 = [Of(js_type::kObject)];
                                &raw const t_266
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_265.live()
                },
                {
                    *t_267.p() = vector_BuiltinFunction::new();
                    t_267.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_264.live());
        }
        {
            let mut t_270 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_269, vector_ArgSpec);
            rt::temp!(t_271, vector_BuiltinFunction);
            rt::temp!(t_268, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_268.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"FinalizationRegistry".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                js_type::kFinalizationRegistry,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_269.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_270 = [Callback(1)];
                                &raw const t_270
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_269.live()
                },
                {
                    *t_271.p() = vector_BuiltinFunction::new();
                    t_271.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_268.live());
        }
        // --- Iterator helpers (row 4) ----------------------------------------------

        // Fuzzilli: jsIterator and jsIteratorConstructor. Iterator itself is
        // abstract: CodeGen makes iterators with Iterator.from or values().
        {
            let mut t_286 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_273, vector_ArgSpec);
            let mut t_287 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_274, vector_ArgSpec);
            let mut t_288 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_275, vector_ArgSpec);
            let mut t_289 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_276, vector_ArgSpec);
            let mut t_290 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_277, vector_ArgSpec);
            let mut t_291 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_278, vector_ArgSpec);
            let mut t_292 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_279, vector_ArgSpec);
            let mut t_293 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_280, vector_ArgSpec);
            rt::temp!(t_294, vector_ArgSpec);
            let mut t_295 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_281, vector_ArgSpec);
            let mut t_296 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_282, vector_ArgSpec);
            let mut t_297 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_283, vector_ArgSpec);
            let mut t_298 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_284, vector_ArgSpec);
            let mut t_299 = rt::room!([BuiltinFunction; 13]);
            rt::temp!(t_272, vector_BuiltinFunction);
            let mut t_300 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_285, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_272.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_299 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"next".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kObject,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_273.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_286 = [Opt(Any())];
                                                &raw const t_286
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_273.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"return".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kObject,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_274.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_287 = [Opt(Any())];
                                                &raw const t_287
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_274.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"map".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_275.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_288 = [Callback(2)];
                                                &raw const t_288
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_275.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"filter".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_276.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_289 = [Callback(2)];
                                                &raw const t_289
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_276.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"take".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_277.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_290 = [Length()];
                                                &raw const t_290
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_277.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"drop".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_278.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_291 = [Length()];
                                                &raw const t_291
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_278.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"flatMap".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_279.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_292 = [Callback(2)];
                                                &raw const t_292
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_279.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"reduce".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_280.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_293 = [Callback(3), Opt(Any())];
                                                &raw const t_293
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_280.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toArray".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kArray,
                                {
                                    *t_294.p() = vector_ArgSpec::new();
                                    t_294.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"forEach".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_281.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_295 = [Callback(2)];
                                                &raw const t_295
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_281.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"some".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_282.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_296 = [Callback(2)];
                                                &raw const t_296
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_282.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"every".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_283.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_297 = [Callback(2)];
                                                &raw const t_297
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_283.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"find".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_284.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_298 = [Callback(2)];
                                                &raw const t_298
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_284.live()
                                },
                            ),
                        ];
                        &raw const t_299
                    } as *const BuiltinFunction,
                    __size_: 13,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kIterator, t_272.live(), {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_285.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_300 = [
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"done".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"value".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_300
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 2,
                    },
                );
                t_285.live()
            });
        }
        {
            let mut t_306 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_303, vector_ArgSpec);
            let mut t_307 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_304, vector_ArgSpec);
            let mut t_308 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_305, vector_ArgSpec);
            rt::temp!(t_301, BuiltinGlobal);
            let v_302 = t_301.p();
            (*v_302).name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"Iterator".as_ptr(),
                __size_: 8,
                _of: std::marker::PhantomData,
            };
            (*v_302).type_ = js_type::kClass;
            (*v_302).constructible = false;
            (*v_302).instance_type = js_type::kIterator;
            (*v_302).min_args = 0;
            (*v_302).max_args = 0;
            let t_309: [BuiltinFunction; 3] = [
                Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"from".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIterator,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_303.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_306 = [Iterable(js_type::kUnknown)];
                                    &raw const t_306
                                } as *const ArgSpec,
                                __size_: 1,
                            },
                        );
                        t_303.live()
                    },
                ),
                Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"concat".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIterator,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_304.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_307 = [Iterable(js_type::kUnknown), Rest(Iterable(js_type::kUnknown))];
                                    &raw const t_307
                                } as *const ArgSpec,
                                __size_: 2,
                            },
                        );
                        t_304.live()
                    },
                ),
                Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"zip".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIterator,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_305.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_308 = [
                                        Iterable(js_type::kArray),
                                        Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"IteratorZipOptions".as_ptr(),
                                            __size_: 18,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t_308
                                } as *const ArgSpec,
                                __size_: 2,
                            },
                        );
                        t_305.live()
                    },
                ),
            ];
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                &raw mut (*v_302).static_methods,
                initializer_list::<BuiltinFunction> {
                    __begin_: &raw const t_309 as *const BuiltinFunction,
                    __size_: 3,
                },
            );
            let t_310: [basic_string_view<i8, char_traits_i8>; 1] = [basic_string_view::<i8, char_traits_i8> {
                __data_: c"prototype".as_ptr(),
                __size_: 9,
                _of: std::marker::PhantomData,
            }];
            vector_string_view::__Cr_ctor_T_494ed(
                &raw mut (*v_302).static_properties,
                initializer_list_string_view {
                    __begin_: &raw const t_310 as *const basic_string_view<i8, char_traits_i8>,
                    __size_: 1,
                },
            );
            (*v_302).params = __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d();
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_301.live());
        }
        // Typed arrays, arrays and strings return iterators too.
        {
            rt::temp!(t_312, vector_ArgSpec);
            rt::temp!(t_313, vector_ArgSpec);
            rt::temp!(t_314, vector_ArgSpec);
            let mut t_315 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_311, vector_BuiltinFunction);
            rt::temp!(t_316, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_311.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_315 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"keys".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_312.p() = vector_ArgSpec::new();
                                    t_312.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"values".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_313.p() = vector_ArgSpec::new();
                                    t_313.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"entries".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_314.p() = vector_ArgSpec::new();
                                    t_314.live()
                                },
                            ),
                        ];
                        &raw const t_315
                    } as *const BuiltinFunction,
                    __size_: 3,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kArray, t_311.live(), {
                *t_316.p() = vector_string_view::new();
                t_316.live()
            });
        }
        {
            rt::temp!(t_318, vector_ArgSpec);
            rt::temp!(t_319, vector_ArgSpec);
            rt::temp!(t_320, vector_ArgSpec);
            let mut t_321 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_317, vector_BuiltinFunction);
            rt::temp!(t_322, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_317.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_321 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"keys".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_318.p() = vector_ArgSpec::new();
                                    t_318.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"values".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_319.p() = vector_ArgSpec::new();
                                    t_319.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"entries".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kIterator,
                                {
                                    *t_320.p() = vector_ArgSpec::new();
                                    t_320.live()
                                },
                            ),
                        ];
                        &raw const t_321
                    } as *const BuiltinFunction,
                    __size_: 3,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kTypedArray, t_317.live(), {
                *t_322.p() = vector_string_view::new();
                t_322.live()
            });
        }
        // --- DisposableStack and AsyncDisposableStack (row 8) ----------------------

        // Fuzzilli: jsDisposableStacks and jsAsyncDisposableStacks. use() needs a
        // disposable or null: a null or undefined value is always valid.
        {
            let mut t_328 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_324, vector_ArgSpec);
            let mut t_329 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_325, vector_ArgSpec);
            let mut t_330 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_326, vector_ArgSpec);
            rt::temp!(t_331, vector_ArgSpec);
            rt::temp!(t_332, vector_ArgSpec);
            let mut t_333 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_323, vector_BuiltinFunction);
            let mut t_334 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_327, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_323.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_333 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"use".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_324.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_328 = [Of(js_type::kNullish)];
                                                &raw const t_328
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_324.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"adopt".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_325.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_329 = [Any(), Callback(1)];
                                                &raw const t_329
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_325.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"defer".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_326.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_330 = [Callback(0)];
                                                &raw const t_330
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_326.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"move".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kDisposableStack,
                                {
                                    *t_331.p() = vector_ArgSpec::new();
                                    t_331.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"dispose".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    *t_332.p() = vector_ArgSpec::new();
                                    t_332.live()
                                },
                            ),
                        ];
                        &raw const t_333
                    } as *const BuiltinFunction,
                    __size_: 5,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kDisposableStack, t_323.live(), {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_327.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_334 = [basic_string_view::<i8, char_traits_i8> {
                                __data_: c"disposed".as_ptr(),
                                __size_: 8,
                                _of: std::marker::PhantomData,
                            }];
                            &raw const t_334
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 1,
                    },
                );
                t_327.live()
            });
        }
        {
            let mut t_340 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_336, vector_ArgSpec);
            let mut t_341 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_337, vector_ArgSpec);
            let mut t_342 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_338, vector_ArgSpec);
            rt::temp!(t_343, vector_ArgSpec);
            rt::temp!(t_344, vector_ArgSpec);
            let mut t_345 = rt::room!([BuiltinFunction; 5]);
            rt::temp!(t_335, vector_BuiltinFunction);
            let mut t_346 = rt::room!([basic_string_view<i8, char_traits_i8>; 1]);
            rt::temp!(t_339, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_335.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_345 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"use".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_336.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_340 = [Of(js_type::kNullish)];
                                                &raw const t_340
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_336.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"adopt".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_337.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_341 = [Any(), Callback(1)];
                                                &raw const t_341
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_337.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"defer".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNullish,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_338.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_342 = [Callback(0)];
                                                &raw const t_342
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_338.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"move".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kAsyncDisposableStack,
                                {
                                    *t_343.p() = vector_ArgSpec::new();
                                    t_343.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"disposeAsync".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kPromise,
                                {
                                    *t_344.p() = vector_ArgSpec::new();
                                    t_344.live()
                                },
                            ),
                        ];
                        &raw const t_345
                    } as *const BuiltinFunction,
                    __size_: 5,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kAsyncDisposableStack,
                t_335.live(),
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_339.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_346 = [basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"disposed".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                }];
                                &raw const t_346
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 1,
                        },
                    );
                    t_339.live()
                },
            );
        }
        {
            rt::temp!(t_348, vector_ArgSpec);
            rt::temp!(t_349, vector_BuiltinFunction);
            rt::temp!(t_347, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_347.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"DisposableStack".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                js_type::kDisposableStack,
                {
                    *t_348.p() = vector_ArgSpec::new();
                    t_348.live()
                },
                {
                    *t_349.p() = vector_BuiltinFunction::new();
                    t_349.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_347.live());
        }
        {
            rt::temp!(t_351, vector_ArgSpec);
            rt::temp!(t_352, vector_BuiltinFunction);
            rt::temp!(t_350, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_350.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"AsyncDisposableStack".as_ptr(),
                    __size_: 20,
                    _of: std::marker::PhantomData,
                },
                js_type::kAsyncDisposableStack,
                {
                    *t_351.p() = vector_ArgSpec::new();
                    t_351.live()
                },
                {
                    *t_352.p() = vector_BuiltinFunction::new();
                    t_352.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_350.live());
        }
        // --- Date (row 5)
        // -----------------------------------------------------------

        // Fuzzilli: jsDate and jsDateConstructor.
        {
            let mut list = vector_BuiltinFunction::new();
            let _list_3 = rt::guard(&raw mut list);
            {
                rt::local!(t_353, [*const i8; 20]);
                *(t_353 as *mut *const i8) = c"getDate".as_ptr();
                *(t_353 as *mut *const i8).add(1) = c"getDay".as_ptr();
                *(t_353 as *mut *const i8).add(2) = c"getFullYear".as_ptr();
                *(t_353 as *mut *const i8).add(3) = c"getHours".as_ptr();
                *(t_353 as *mut *const i8).add(4) = c"getMilliseconds".as_ptr();
                *(t_353 as *mut *const i8).add(5) = c"getMinutes".as_ptr();
                *(t_353 as *mut *const i8).add(6) = c"getMonth".as_ptr();
                *(t_353 as *mut *const i8).add(7) = c"getSeconds".as_ptr();
                *(t_353 as *mut *const i8).add(8) = c"getTime".as_ptr();
                *(t_353 as *mut *const i8).add(9) = c"getTimezoneOffset".as_ptr();
                *(t_353 as *mut *const i8).add(10) = c"getUTCDate".as_ptr();
                *(t_353 as *mut *const i8).add(11) = c"getUTCDay".as_ptr();
                *(t_353 as *mut *const i8).add(12) = c"getUTCFullYear".as_ptr();
                *(t_353 as *mut *const i8).add(13) = c"getUTCHours".as_ptr();
                *(t_353 as *mut *const i8).add(14) = c"getUTCMilliseconds".as_ptr();
                *(t_353 as *mut *const i8).add(15) = c"getUTCMinutes".as_ptr();
                *(t_353 as *mut *const i8).add(16) = c"getUTCMonth".as_ptr();
                *(t_353 as *mut *const i8).add(17) = c"getUTCSeconds".as_ptr();
                *(t_353 as *mut *const i8).add(18) = c"getYear".as_ptr();
                *(t_353 as *mut *const i8).add(19) = c"valueOf".as_ptr();
                let range_2 = initializer_list::<*const i8> { __begin_: t_353 as *const *const i8, __size_: 20 };
                for getter in rt::values(range_2.begin(), range_2.end()) {
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(getter),
                            js_type::kNumber,
                            &mut rt::scoped(vector_ArgSpec::new()).0,
                        ),
                    );
                }
            }
            {
                rt::local!(t_354, [*const i8; 6]);
                *(t_354 as *mut *const i8) = c"toDateString".as_ptr();
                *(t_354 as *mut *const i8).add(1) = c"toTimeString".as_ptr();
                *(t_354 as *mut *const i8).add(2) = c"toString".as_ptr();
                *(t_354 as *mut *const i8).add(3) = c"toUTCString".as_ptr();
                *(t_354 as *mut *const i8).add(4) = c"toGMTString".as_ptr();
                *(t_354 as *mut *const i8).add(5) = c"toJSON".as_ptr();
                let range_3 = initializer_list::<*const i8> { __begin_: t_354 as *const *const i8, __size_: 6 };
                for to in rt::values(range_3.begin(), range_3.end()) {
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(to),
                            js_type::kString,
                            &mut rt::scoped(vector_ArgSpec::new()).0,
                        ),
                    );
                }
            }
            {
                let mut t_355 = rt::room!([*const i8; 3]);
                *(&raw mut t_355 as *mut *const i8) = c"toLocaleString".as_ptr();
                *(&raw mut t_355 as *mut *const i8).add(1) = c"toLocaleDateString".as_ptr();
                *(&raw mut t_355 as *mut *const i8).add(2) = c"toLocaleTimeString".as_ptr();
                let range_4 =
                    initializer_list::<*const i8> { __begin_: &raw mut t_355 as *const *const i8, __size_: 3 };
                for to in rt::values(range_4.begin(), range_4.end()) {
                    {
                        let mut t_357 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_356, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(to),
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_356.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_357 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_357
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_356.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t_359 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_358, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"setTime".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kNumber,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_358.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_359 = [Int()];
                                        &raw const t_359
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_358.live()
                        },
                    ),
                );
            }
            {
                let mut t_360 = rt::room!([*const i8; 2]);
                *(&raw mut t_360 as *mut *const i8) = c"set".as_ptr();
                *(&raw mut t_360 as *mut *const i8).add(1) = c"setUTC".as_ptr();
                let range_5 =
                    initializer_list::<*const i8> { __begin_: &raw mut t_360 as *const *const i8, __size_: 2 };
                for prefix in rt::values(range_5.begin(), range_5.end()) {
                    let p = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(prefix);
                    let utc = p.size() > 3;
                    {
                        let mut t_362 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_361, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCMilliseconds".as_ptr(),
                                        __size_: 18,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setMilliseconds".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_361.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_362 = [Range(0, 999)];
                                                &raw const t_362
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_361.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_364 = rt::room!([ArgSpec; 2]);
                        rt::temp!(t_363, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCSeconds".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setSeconds".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_363.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_364 = [Range(0, 59), Opt(Range(0, 999))];
                                                &raw const t_364
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_363.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_366 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_365, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCMinutes".as_ptr(),
                                        __size_: 13,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setMinutes".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_365.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_366 = [Range(0, 59), Opt(Range(0, 59)), Opt(Range(0, 999))];
                                                &raw const t_366
                                            } as *const ArgSpec,
                                            __size_: 3,
                                        },
                                    );
                                    t_365.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_368 = rt::room!([ArgSpec; 4]);
                        rt::temp!(t_367, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCHours".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setHours".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_367.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_368 = [
                                                    Range(0, 23),
                                                    Opt(Range(0, 59)),
                                                    Opt(Range(0, 59)),
                                                    Opt(Range(0, 999)),
                                                ];
                                                &raw const t_368
                                            } as *const ArgSpec,
                                            __size_: 4,
                                        },
                                    );
                                    t_367.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_370 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_369, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCDate".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setDate".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_369.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_370 = [Range(1, 31)];
                                                &raw const t_370
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_369.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_372 = rt::room!([ArgSpec; 2]);
                        rt::temp!(t_371, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCMonth".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setMonth".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_371.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_372 = [Range(0, 11), Opt(Range(1, 31))];
                                                &raw const t_372
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_371.live()
                                },
                            ),
                        );
                    }
                    {
                        let mut t_374 = rt::room!([ArgSpec; 3]);
                        rt::temp!(t_373, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                if utc {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setUTCFullYear".as_ptr(),
                                        __size_: 14,
                                        _of: std::marker::PhantomData,
                                    }
                                } else {
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"setFullYear".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    }
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_373.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_374 = [Range(1900, 2100), Opt(Range(0, 11)), Opt(Range(1, 31))];
                                                &raw const t_374
                                            } as *const ArgSpec,
                                            __size_: 3,
                                        },
                                    );
                                    t_373.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t_376 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_375, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"setYear".as_ptr(),
                            __size_: 7,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kNumber,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_375.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_376 = [Range(0, 199)];
                                        &raw const t_376
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_375.live()
                        },
                    ),
                );
            }
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kDate,
                &mut rt::scoped(vector_BuiltinFunction::__Cr_new_T_8c437(&raw mut list)).0,
                &mut rt::scoped(vector_string_view::new()).0,
            );
            {
                let mut t_382 = rt::room!([ArgSpec; 7]);
                rt::temp!(t_378, vector_ArgSpec);
                rt::temp!(t_383, vector_ArgSpec);
                let mut t_384 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_380, vector_ArgSpec);
                let mut t_385 = rt::room!([ArgSpec; 7]);
                rt::temp!(t_381, vector_ArgSpec);
                let mut t_386 = rt::room!([BuiltinFunction; 3]);
                rt::temp!(t_379, vector_BuiltinFunction);
                rt::temp!(t_377, BuiltinGlobal);
                Environment_AddTypedModel_Lambda_223::call(
                    t_377.p(),
                    &raw const constructor,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Date".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kDate,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_378.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_382 = [
                                        Opt(Range(1900, 2100)),
                                        Opt(Range(0, 11)),
                                        Opt(Range(1, 31)),
                                        Opt(Range(0, 23)),
                                        Opt(Range(0, 59)),
                                        Opt(Range(0, 59)),
                                        Opt(Range(0, 999)),
                                    ];
                                    &raw const t_382
                                } as *const ArgSpec,
                                __size_: 7,
                            },
                        );
                        t_378.live()
                    },
                    {
                        vector_BuiltinFunction::__Cr_ctor_T_494ed(
                            t_379.p(),
                            initializer_list::<BuiltinFunction> {
                                __begin_: {
                                    t_386 = [
                                        Environment_AddTypedModel_Lambda_120::call(
                                            &raw const sig,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"now".as_ptr(),
                                                __size_: 3,
                                                _of: std::marker::PhantomData,
                                            },
                                            js_type::kNumber,
                                            {
                                                *t_383.p() = vector_ArgSpec::new();
                                                t_383.live()
                                            },
                                        ),
                                        Environment_AddTypedModel_Lambda_120::call(
                                            &raw const sig,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"parse".as_ptr(),
                                                __size_: 5,
                                                _of: std::marker::PhantomData,
                                            },
                                            js_type::kNumber,
                                            {
                                                vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                    t_380.p(),
                                                    initializer_list::<ArgSpec> {
                                                        __begin_: {
                                                            t_384 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"DateString".as_ptr(),
                                                                __size_: 10,
                                                                _of: std::marker::PhantomData,
                                                            })];
                                                            &raw const t_384
                                                        }
                                                            as *const ArgSpec,
                                                        __size_: 1,
                                                    },
                                                );
                                                t_380.live()
                                            },
                                        ),
                                        Environment_AddTypedModel_Lambda_120::call(
                                            &raw const sig,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"UTC".as_ptr(),
                                                __size_: 3,
                                                _of: std::marker::PhantomData,
                                            },
                                            js_type::kNumber,
                                            {
                                                vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                    t_381.p(),
                                                    initializer_list::<ArgSpec> {
                                                        __begin_: {
                                                            t_385 = [
                                                                Range(1900, 2100),
                                                                Opt(Range(0, 11)),
                                                                Opt(Range(1, 31)),
                                                                Opt(Range(0, 23)),
                                                                Opt(Range(0, 59)),
                                                                Opt(Range(0, 59)),
                                                                Opt(Range(0, 999)),
                                                            ];
                                                            &raw const t_385
                                                        }
                                                            as *const ArgSpec,
                                                        __size_: 7,
                                                    },
                                                );
                                                t_381.live()
                                            },
                                        ),
                                    ];
                                    &raw const t_386
                                } as *const BuiltinFunction,
                                __size_: 3,
                            },
                        );
                        t_379.live()
                    },
                );
                Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_377.live());
            }
        }
        // --- Promise statics (row 9)
        // ------------------------------------------------

        // Fuzzilli: jsPromiseConstructor. The combinators take an iterable of
        // promises, thenables and values. Promise.reject() is left out: d8 counts
        // a rejection that nothing handles as a failure, so the call only wastes
        // an execution. The PromiseOps generator handles its rejections.
        {
            let mut t_396 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_388, vector_ArgSpec);
            let mut t_397 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_390, vector_ArgSpec);
            let mut t_398 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_391, vector_ArgSpec);
            let mut t_399 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_392, vector_ArgSpec);
            let mut t_400 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_393, vector_ArgSpec);
            let mut t_401 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_394, vector_ArgSpec);
            rt::temp!(t_402, vector_ArgSpec);
            let mut t_403 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_395, vector_ArgSpec);
            let mut t_404 = rt::room!([BuiltinFunction; 7]);
            rt::temp!(t_389, vector_BuiltinFunction);
            rt::temp!(t_387, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_387.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Promise".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                js_type::kPromise,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_388.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_396 = [Callback(2)];
                                &raw const t_396
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_388.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_389.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_404 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"resolve".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_390.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_397 = [Opt(Any())];
                                                        &raw const t_397
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_390.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"all".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_391.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_398 = [Iterable(js_type::kPromise)];
                                                        &raw const t_398
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_391.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"allSettled".as_ptr(),
                                            __size_: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_392.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_399 = [Iterable(js_type::kPromise)];
                                                        &raw const t_399
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_392.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"any".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_393.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_400 = [Iterable(js_type::kPromise)];
                                                        &raw const t_400
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_393.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"race".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_394.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_401 = [Iterable(js_type::kPromise)];
                                                        &raw const t_401
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_394.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"withResolvers".as_ptr(),
                                            __size_: 13,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kObject,
                                        {
                                            *t_402.p() = vector_ArgSpec::new();
                                            t_402.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"try".as_ptr(),
                                            __size_: 3,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kPromise,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_395.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_403 = [Callback(1), Rest(Any())];
                                                        &raw const t_403
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_395.live()
                                        },
                                    ),
                                ];
                                &raw const t_404
                            } as *const BuiltinFunction,
                            __size_: 7,
                        },
                    );
                    t_389.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_387.live());
        }
        let promise = Environment_AddTypedModel_Lambda_173::call(
            &raw const global,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Promise".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        );
        if !promise.is_null() {
            erase_if_BuiltinFunction_61cf(
                &raw mut (*promise).static_methods,
                Environment_AddTypedModel_Lambda_707 { _empty: 0 },
            );
        }
        {
            let mut t_409 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_406, vector_ArgSpec);
            let mut t_410 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_407, vector_ArgSpec);
            let mut t_411 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_408, vector_ArgSpec);
            let mut t_412 = rt::room!([BuiltinFunction; 3]);
            rt::temp!(t_405, vector_BuiltinFunction);
            rt::temp!(t_413, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_405.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_412 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"then".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kPromise,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_406.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_409 = [Callback(1), Opt(Callback(1))];
                                                &raw const t_409
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_406.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"catch".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kPromise,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_407.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_410 = [Callback(1)];
                                                &raw const t_410
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_407.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"finally".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kPromise,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_408.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_411 = [Callback(0)];
                                                &raw const t_411
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_408.live()
                                },
                            ),
                        ];
                        &raw const t_412
                    } as *const BuiltinFunction,
                    __size_: 3,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kPromise, t_405.live(), {
                *t_413.p() = vector_string_view::new();
                t_413.live()
            });
        }
        // --- JSON, BigInt, Proxy and the typed array constructors -----------------

        // Fuzzilli: jsJSONObject, jsBigIntConstructor, jsProxyConstructor and
        // jsTypedArrayConstructor. The JSON texts are valid, so parse() succeeds.
        {
            let mut t_415 = rt::room!([basic_string_view<i8, char_traits_i8>; 8]);
            rt::temp!(t_414, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"JsonText".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_414.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_415 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"{}".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"[]".as_ptr(),
                                        __size_: 2,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"[1,2,3]".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"{\"a\":1,\"b\":[true,null]}".as_ptr(),
                                        __size_: 23,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"\"str\"".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1e3".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"null".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"{\"__proto__\":{\"x\":1}}".as_ptr(),
                                        __size_: 21,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_415
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 8,
                        },
                    );
                    t_414.live()
                },
            );
        }
        {
            let mut t_417 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_416, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"JsonPrimitive".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_416.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_417 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1".as_ptr(),
                                        __size_: 1,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"-0.5".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"\"s\"".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"null".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"true".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"1e400".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_417
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_416.live()
                },
            );
        }
        {
            let mut t_424 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_420, vector_ArgSpec);
            let mut t_425 = rt::room!([ArgSpec; 3]);
            rt::temp!(t_421, vector_ArgSpec);
            let mut t_426 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_422, vector_ArgSpec);
            let mut t_427 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_423, vector_ArgSpec);
            let mut t_428 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_419, vector_BuiltinFunction);
            rt::temp!(t_429, vector_string_view);
            rt::temp!(t_418, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_233::call(
                t_418.p(),
                &raw const ns,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"JSON".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_419.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_428 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"parse".as_ptr(),
                                            __size_: 5,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kUnknown,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_420.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_424 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"JsonText".as_ptr(),
                                                                __size_: 8,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Callback(2)),
                                                        ];
                                                        &raw const t_424
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_420.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"stringify".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kString,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_421.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_425 = [Any(), Opt(Callback(2)), Opt(Range(0, 4))];
                                                        &raw const t_425
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 3,
                                                },
                                            );
                                            t_421.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"rawJSON".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kObject,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_422.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_426 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"JsonPrimitive".as_ptr(),
                                                            __size_: 13,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_426
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_422.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"isRawJSON".as_ptr(),
                                            __size_: 9,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kBoolean,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_423.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_427 = [Any()];
                                                        &raw const t_427
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_423.live()
                                        },
                                    ),
                                ];
                                &raw const t_428
                            } as *const BuiltinFunction,
                            __size_: 4,
                        },
                    );
                    t_419.live()
                },
                {
                    *t_429.p() = vector_string_view::new();
                    t_429.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_418.live());
        }
        let bigint = Environment_AddTypedModel_Lambda_173::call(
            &raw const global,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"BigInt".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        );
        if !bigint.is_null() {
            {
                let mut t_431 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_430, vector_ArgSpec);
                vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                    t_430.p(),
                    initializer_list::<ArgSpec> {
                        __begin_: {
                            t_431 = [Int()];
                            &raw const t_431
                        } as *const ArgSpec,
                        __size_: 1,
                    },
                );
                (*bigint).params = Self::KeepParams(this, t_430.live());
            }
        }
        {
            let mut t_436 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_433, vector_ArgSpec);
            let mut t_437 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_435, vector_ArgSpec);
            let mut t_438 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_434, vector_BuiltinFunction);
            rt::temp!(t_432, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_432.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Proxy".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_433.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_436 = [Of(js_type::kObject), Of(js_type::kObject)];
                                &raw const t_436
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_433.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_434.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_438 = [Environment_AddTypedModel_Lambda_120::call(
                                    &raw const sig,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"revocable".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    js_type::kObject,
                                    {
                                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                            t_435.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin_: {
                                                    t_437 = [Of(js_type::kObject), Of(js_type::kObject)];
                                                    &raw const t_437
                                                }
                                                    as *const ArgSpec,
                                                __size_: 2,
                                            },
                                        );
                                        t_435.live()
                                    },
                                )];
                                &raw const t_438
                            } as *const BuiltinFunction,
                            __size_: 1,
                        },
                    );
                    t_434.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_432.live());
        }
        {
            rt::local!(t_439, [*const i8; 12]);
            *(t_439 as *mut *const i8) = c"Uint8Array".as_ptr();
            *(t_439 as *mut *const i8).add(1) = c"Int8Array".as_ptr();
            *(t_439 as *mut *const i8).add(2) = c"Uint8ClampedArray".as_ptr();
            *(t_439 as *mut *const i8).add(3) = c"Int16Array".as_ptr();
            *(t_439 as *mut *const i8).add(4) = c"Uint16Array".as_ptr();
            *(t_439 as *mut *const i8).add(5) = c"Int32Array".as_ptr();
            *(t_439 as *mut *const i8).add(6) = c"Uint32Array".as_ptr();
            *(t_439 as *mut *const i8).add(7) = c"Float16Array".as_ptr();
            *(t_439 as *mut *const i8).add(8) = c"Float32Array".as_ptr();
            *(t_439 as *mut *const i8).add(9) = c"Float64Array".as_ptr();
            *(t_439 as *mut *const i8).add(10) = c"BigInt64Array".as_ptr();
            *(t_439 as *mut *const i8).add(11) = c"BigUint64Array".as_ptr();
            let range_6 = initializer_list::<*const i8> { __begin_: t_439 as *const *const i8, __size_: 12 };
            for name in rt::values(range_6.begin(), range_6.end()) {
                {
                    let mut t_442 = rt::room!([ArgSpec; 1]);
                    rt::temp!(t_441, vector_ArgSpec);
                    rt::temp!(t_443, vector_BuiltinFunction);
                    rt::temp!(t_440, BuiltinGlobal);
                    Environment_AddTypedModel_Lambda_223::call(
                        t_440.p(),
                        &raw const constructor,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
                        js_type::kTypedArray,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_441.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_442 = [Opt(Length())];
                                        &raw const t_442
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_441.live()
                        },
                        {
                            *t_443.p() = vector_BuiltinFunction::new();
                            t_443.live()
                        },
                    );
                    Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_440.live());
                }
            }
        }
        // --- Uint8Array base64 and hex (row 7) -------------------------------------

        // Fuzzilli: jsTypedArrayConstructor("Uint8Array") and the extra methods
        // of jsTypedArrays("Uint8Array"). Only Uint8Array has them, so the
        // methods are signatures for discovered paths, not methods of the coarse
        // typed array type.
        {
            let mut t_448 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_446, vector_ArgSpec);
            let mut t_449 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_447, vector_ArgSpec);
            rt::temp!(t_444, BuiltinGlobal);
            let v_445 = t_444.p();
            (*v_445).name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"Uint8Array".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            };
            (*v_445).type_ = js_type::kClass;
            (*v_445).constructible = true;
            (*v_445).instance_type = js_type::kTypedArray;
            (*v_445).min_args = 0;
            (*v_445).max_args = 3;
            let t_450: [BuiltinFunction; 2] = [
                Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"fromBase64".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kTypedArray,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_446.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_448 = [
                                        Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Base64String".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        }),
                                        Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"FromBase64Options".as_ptr(),
                                            __size_: 17,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t_448
                                } as *const ArgSpec,
                                __size_: 2,
                            },
                        );
                        t_446.live()
                    },
                ),
                Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"fromHex".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kTypedArray,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_447.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_449 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"HexString".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    })];
                                    &raw const t_449
                                } as *const ArgSpec,
                                __size_: 1,
                            },
                        );
                        t_447.live()
                    },
                ),
            ];
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                &raw mut (*v_445).static_methods,
                initializer_list::<BuiltinFunction> {
                    __begin_: &raw const t_450 as *const BuiltinFunction,
                    __size_: 2,
                },
            );
            (*v_445).static_properties = vector_string_view::new();
            (*v_445).params = __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d();
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_444.live());
        }
        {
            let mut t_452 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_451, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Uint8Array".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"toBase64".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                true,
                js_type::kString,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_451.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_452 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"ToBase64Options".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                }))];
                                &raw const t_452
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_451.live()
                },
            );
        }
        Environment_AddTypedModel_Lambda_253::call(
            &raw const discovered,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"Uint8Array".as_ptr(),
                __size_: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"toHex".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
            true,
            js_type::kString,
            &mut rt::scoped(vector_ArgSpec::new()).0,
        );
        {
            let mut t_454 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_453, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Uint8Array".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"setFromBase64".as_ptr(),
                    __size_: 13,
                    _of: std::marker::PhantomData,
                },
                true,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_453.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_454 = [
                                    Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Base64String".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"FromBase64Options".as_ptr(),
                                        __size_: 17,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_454
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_453.live()
                },
            );
        }
        {
            let mut t_456 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_455, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Uint8Array".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"setFromHex".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
                true,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_455.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_456 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"HexString".as_ptr(),
                                    __size_: 9,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t_456
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_455.live()
                },
            );
        }
        // --- String: Annex B and the other methods (section (d), String row) ------

        // Fuzzilli: jsString. The Annex B methods wrap the string in HTML tags.
        {
            let mut list = vector_BuiltinFunction::new();
            let _list_4 = rt::guard(&raw mut list);
            {
                rt::local!(t_457, [*const i8; 14]);
                *(t_457 as *mut *const i8) = c"big".as_ptr();
                *(t_457 as *mut *const i8).add(1) = c"blink".as_ptr();
                *(t_457 as *mut *const i8).add(2) = c"bold".as_ptr();
                *(t_457 as *mut *const i8).add(3) = c"fixed".as_ptr();
                *(t_457 as *mut *const i8).add(4) = c"italics".as_ptr();
                *(t_457 as *mut *const i8).add(5) = c"small".as_ptr();
                *(t_457 as *mut *const i8).add(6) = c"strike".as_ptr();
                *(t_457 as *mut *const i8).add(7) = c"sub".as_ptr();
                *(t_457 as *mut *const i8).add(8) = c"sup".as_ptr();
                *(t_457 as *mut *const i8).add(9) = c"trimStart".as_ptr();
                *(t_457 as *mut *const i8).add(10) = c"trimEnd".as_ptr();
                *(t_457 as *mut *const i8).add(11) = c"trimLeft".as_ptr();
                *(t_457 as *mut *const i8).add(12) = c"trimRight".as_ptr();
                *(t_457 as *mut *const i8).add(13) = c"toWellFormed".as_ptr();
                let range_7 = initializer_list::<*const i8> { __begin_: t_457 as *const *const i8, __size_: 14 };
                for name in rt::values(range_7.begin(), range_7.end()) {
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
                            js_type::kString,
                            &mut rt::scoped(vector_ArgSpec::new()).0,
                        ),
                    );
                }
            }
            {
                let mut t_458 = rt::room!([*const i8; 4]);
                *(&raw mut t_458 as *mut *const i8) = c"anchor".as_ptr();
                *(&raw mut t_458 as *mut *const i8).add(1) = c"fontcolor".as_ptr();
                *(&raw mut t_458 as *mut *const i8).add(2) = c"fontsize".as_ptr();
                *(&raw mut t_458 as *mut *const i8).add(3) = c"link".as_ptr();
                let range_8 =
                    initializer_list::<*const i8> { __begin_: &raw mut t_458 as *const *const i8, __size_: 4 };
                for name in rt::values(range_8.begin(), range_8.end()) {
                    {
                        let mut t_460 = rt::room!([ArgSpec; 1]);
                        rt::temp!(t_459, vector_ArgSpec);
                        vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                            &raw mut list,
                            &mut Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_459.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_460 = [Opt(Of(js_type::kString))];
                                                &raw const t_460
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_459.live()
                                },
                            ),
                        );
                    }
                }
            }
            {
                let mut t_462 = rt::room!([ArgSpec; 2]);
                rt::temp!(t_461, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"lastIndexOf".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kNumber,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_461.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_462 = [Of(js_type::kString), Opt(Index())];
                                        &raw const t_462
                                    } as *const ArgSpec,
                                    __size_: 2,
                                },
                            );
                            t_461.live()
                        },
                    ),
                );
            }
            {
                let mut t_464 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_463, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"toLocaleLowerCase".as_ptr(),
                            __size_: 17,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kString,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_463.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_464 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Locale".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t_464
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_463.live()
                        },
                    ),
                );
            }
            {
                let mut t_466 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_465, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"toLocaleUpperCase".as_ptr(),
                            __size_: 17,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kString,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_465.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_466 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Locale".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t_466
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_465.live()
                        },
                    ),
                );
            }
            {
                let mut t_468 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_467, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"normalize".as_ptr(),
                            __size_: 9,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kString,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_467.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_468 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"NormalizationForm".as_ptr(),
                                            __size_: 17,
                                            _of: std::marker::PhantomData,
                                        }))];
                                        &raw const t_468
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_467.live()
                        },
                    ),
                );
            }
            {
                let mut t_470 = rt::room!([ArgSpec; 1]);
                rt::temp!(t_469, vector_ArgSpec);
                vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                    &raw mut list,
                    &mut Environment_AddTypedModel_Lambda_120::call(
                        &raw const sig,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"matchAll".as_ptr(),
                            __size_: 8,
                            _of: std::marker::PhantomData,
                        },
                        js_type::kIterator,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_469.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_470 = [Of(js_type::kRegExp)];
                                        &raw const t_470
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_469.live()
                        },
                    ),
                );
            }
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kString,
                &mut rt::scoped(vector_BuiltinFunction::__Cr_new_T_8c437(&raw mut list)).0,
                &mut rt::scoped(vector_string_view::new()).0,
            );
        }
        // --- Temporal (row 3)
        // -------------------------------------------------------

        // Fuzzilli: jsTemporalObject, jsTemporalNow and the 8 Temporal types with
        // their constructors. The arguments stay in range: a constructor gets
        // valid fields, from() gets a valid string or property bag.
        let duration_like = Options(basic_string_view::<i8, char_traits_i8> {
            __data_: c"TemporalDurationLike".as_ptr(),
            __size_: 20,
            _of: std::marker::PhantomData,
        });
        let time_duration_like = Options(basic_string_view::<i8, char_traits_i8> {
            __data_: c"TemporalTimeDurationLike".as_ptr(),
            __size_: 24,
            _of: std::marker::PhantomData,
        });
        {
            let mut t_480 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_472, vector_ArgSpec);
            rt::temp!(t_481, vector_ArgSpec);
            rt::temp!(t_482, vector_ArgSpec);
            let mut t_483 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_473, vector_ArgSpec);
            let mut t_484 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_474, vector_ArgSpec);
            let mut t_485 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_475, vector_ArgSpec);
            let mut t_486 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_476, vector_ArgSpec);
            let mut t_487 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_477, vector_ArgSpec);
            rt::temp!(t_488, vector_ArgSpec);
            let mut t_489 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_478, vector_ArgSpec);
            let mut t_490 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_471, vector_BuiltinFunction);
            let mut t_491 = rt::room!([basic_string_view<i8, char_traits_i8>; 12]);
            rt::temp!(t_479, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_471.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_490 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_472.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_480 = [duration_like];
                                                &raw const t_480
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_472.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"negated".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    *t_481.p() = vector_ArgSpec::new();
                                    t_481.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"abs".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    *t_482.p() = vector_ArgSpec::new();
                                    t_482.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_473.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_483 = [time_duration_like];
                                                &raw const t_483
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_473.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_474.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_484 = [time_duration_like];
                                                &raw const t_484
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_474.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"round".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_475.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_485 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalDurationRound".as_ptr(),
                                                    __size_: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_485
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_475.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"total".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kNumber,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_476.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_486 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalDurationTotal".as_ptr(),
                                                    __size_: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_486
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_476.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_477.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_487 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_487
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_477.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_488.p() = vector_ArgSpec::new();
                                    t_488.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_478.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_489 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_489
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_478.live()
                                },
                            ),
                        ];
                        &raw const t_490
                    } as *const BuiltinFunction,
                    __size_: 10,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kTemporalDuration, t_471.live(), {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_479.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_491 = [
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"years".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"months".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"weeks".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"days".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"hours".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"minutes".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"seconds".as_ptr(),
                                    __size_: 7,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"milliseconds".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"microseconds".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"nanoseconds".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"sign".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"blank".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_491
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 12,
                    },
                );
                t_479.live()
            });
        }
        {
            let mut t_497 = rt::room!([ArgSpec; 10]);
            rt::temp!(t_493, vector_ArgSpec);
            let mut t_498 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_495, vector_ArgSpec);
            let mut t_499 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_496, vector_ArgSpec);
            let mut t_500 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_494, vector_BuiltinFunction);
            rt::temp!(t_492, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_492.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.Duration".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalDuration,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_493.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_497 = [
                                    Opt(Range(0, 0)),
                                    Opt(Range(0, 0)),
                                    Opt(Range(0, 0)),
                                    Opt(Range(0, 40)),
                                    Opt(Range(0, 30)),
                                    Opt(Range(0, 90)),
                                    Opt(Range(0, 90)),
                                    Opt(Range(0, 1500)),
                                    Opt(Range(0, 1500)),
                                    Opt(Range(0, 1500)),
                                ];
                                &raw const t_497
                            } as *const ArgSpec,
                            __size_: 10,
                        },
                    );
                    t_493.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_494.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_500 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalDuration,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_495.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_498 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"DurationString".as_ptr(),
                                                            __size_: 14,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_498
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_495.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_496.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_499 = [
                                                            Instance(js_type::kTemporalDuration),
                                                            Instance(js_type::kTemporalDuration),
                                                        ];
                                                        &raw const t_499
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_496.live()
                                        },
                                    ),
                                ];
                                &raw const t_500
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_494.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_492.live());
        }
        {
            let mut t_512 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_502, vector_ArgSpec);
            let mut t_513 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_503, vector_ArgSpec);
            let mut t_514 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_504, vector_ArgSpec);
            let mut t_515 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_505, vector_ArgSpec);
            let mut t_516 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_506, vector_ArgSpec);
            let mut t_517 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_507, vector_ArgSpec);
            let mut t_518 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_508, vector_ArgSpec);
            rt::temp!(t_519, vector_ArgSpec);
            let mut t_520 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_509, vector_ArgSpec);
            let mut t_521 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_510, vector_ArgSpec);
            let mut t_522 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_501, vector_BuiltinFunction);
            let mut t_523 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_511, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_501.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_522 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalInstant,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_502.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_512 = [time_duration_like];
                                                &raw const t_512
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_502.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalInstant,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_503.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_513 = [time_duration_like];
                                                &raw const t_513
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_503.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_504.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_514 = [
                                                    Instance(js_type::kTemporalInstant),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_514
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_504.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_505.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_515 = [
                                                    Instance(js_type::kTemporalInstant),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_515
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_505.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"round".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalInstant,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_506.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_516 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalRoundTo".as_ptr(),
                                                    __size_: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_516
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_506.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_507.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_517 = [Instance(js_type::kTemporalInstant)];
                                                &raw const t_517
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_507.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_508.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_518 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_518
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_508.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_519.p() = vector_ArgSpec::new();
                                    t_519.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_509.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_520 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_520
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_509.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toZonedDateTimeISO".as_ptr(),
                                    __size_: 18,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_510.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_521 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TimeZone".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_521
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_510.live()
                                },
                            ),
                        ];
                        &raw const t_522
                    } as *const BuiltinFunction,
                    __size_: 10,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kTemporalInstant, t_501.live(), {
                vector_string_view::__Cr_ctor_T_494ed(
                    t_511.p(),
                    initializer_list_string_view {
                        __begin_: {
                            t_523 = [
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"epochMilliseconds".as_ptr(),
                                    __size_: 17,
                                    _of: std::marker::PhantomData,
                                },
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"epochNanoseconds".as_ptr(),
                                    __size_: 16,
                                    _of: std::marker::PhantomData,
                                },
                            ];
                            &raw const t_523
                        } as *const basic_string_view<i8, char_traits_i8>,
                        __size_: 2,
                    },
                );
                t_511.live()
            });
        }
        {
            let mut t_531 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_525, vector_ArgSpec);
            let mut t_532 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_527, vector_ArgSpec);
            let mut t_533 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_528, vector_ArgSpec);
            let mut t_534 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_529, vector_ArgSpec);
            let mut t_535 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_530, vector_ArgSpec);
            let mut t_536 = rt::room!([BuiltinFunction; 4]);
            rt::temp!(t_526, vector_BuiltinFunction);
            rt::temp!(t_524, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_524.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.Instant".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalInstant,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_525.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_531 = [Of(js_type::kBigInt)];
                                &raw const t_531
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_525.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_526.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_536 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalInstant,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_527.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_532 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"InstantString".as_ptr(),
                                                            __size_: 13,
                                                            _of: std::marker::PhantomData,
                                                        })];
                                                        &raw const t_532
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_527.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"fromEpochMilliseconds".as_ptr(),
                                            __size_: 21,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalInstant,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_528.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_533 = [Int()];
                                                        &raw const t_533
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_528.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"fromEpochNanoseconds".as_ptr(),
                                            __size_: 20,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalInstant,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_529.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_534 = [Of(js_type::kBigInt)];
                                                        &raw const t_534
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_529.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_530.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_535 = [
                                                            Instance(js_type::kTemporalInstant),
                                                            Instance(js_type::kTemporalInstant),
                                                        ];
                                                        &raw const t_535
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_530.live()
                                        },
                                    ),
                                ];
                                &raw const t_536
                            } as *const BuiltinFunction,
                            __size_: 4,
                        },
                    );
                    t_526.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_524.live());
        }
        {
            let mut t_548 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_538, vector_ArgSpec);
            let mut t_549 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_539, vector_ArgSpec);
            let mut t_550 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_540, vector_ArgSpec);
            let mut t_551 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_541, vector_ArgSpec);
            let mut t_552 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_542, vector_ArgSpec);
            let mut t_553 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_543, vector_ArgSpec);
            let mut t_554 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_544, vector_ArgSpec);
            let mut t_555 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_545, vector_ArgSpec);
            rt::temp!(t_556, vector_ArgSpec);
            let mut t_557 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_546, vector_ArgSpec);
            let mut t_558 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_537, vector_BuiltinFunction);
            let mut t_559 = rt::room!([basic_string_view<i8, char_traits_i8>; 6]);
            rt::temp!(t_547, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_537.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_558 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_538.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_548 = [time_duration_like];
                                                &raw const t_548
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_538.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_539.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_549 = [time_duration_like];
                                                &raw const t_549
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_539.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_540.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_550 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalTimeLike".as_ptr(),
                                                        __size_: 16,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_550
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_540.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_541.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_551 = [
                                                    Instance(js_type::kTemporalPlainTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_551
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_541.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_542.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_552 = [
                                                    Instance(js_type::kTemporalPlainTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_552
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_542.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"round".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_543.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_553 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalRoundTo".as_ptr(),
                                                    __size_: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_553
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_543.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_544.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_554 = [Instance(js_type::kTemporalPlainTime)];
                                                &raw const t_554
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_544.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_545.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_555 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_555
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_545.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_556.p() = vector_ArgSpec::new();
                                    t_556.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_546.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_557 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_557
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_546.live()
                                },
                            ),
                        ];
                        &raw const t_558
                    } as *const BuiltinFunction,
                    __size_: 10,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalPlainTime,
                t_537.live(),
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_547.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_559 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hour".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"minute".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"second".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"millisecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"microsecond".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"nanosecond".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_559
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 6,
                        },
                    );
                    t_547.live()
                },
            );
        }
        {
            let mut t_565 = rt::room!([ArgSpec; 6]);
            rt::temp!(t_561, vector_ArgSpec);
            let mut t_566 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_563, vector_ArgSpec);
            let mut t_567 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_564, vector_ArgSpec);
            let mut t_568 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_562, vector_BuiltinFunction);
            rt::temp!(t_560, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_560.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.PlainTime".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalPlainTime,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_561.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_565 = [
                                    Opt(Range(0, 23)),
                                    Opt(Range(0, 59)),
                                    Opt(Range(0, 59)),
                                    Opt(Range(0, 999)),
                                    Opt(Range(0, 999)),
                                    Opt(Range(0, 999)),
                                ];
                                &raw const t_565
                            } as *const ArgSpec,
                            __size_: 6,
                        },
                    );
                    t_561.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_562.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_568 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_563.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_566 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"PlainTimeString".as_ptr(),
                                                                __size_: 15,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"TemporalOverflowOptions".as_ptr(),
                                                                __size_: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_566
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_563.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_564.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_567 = [
                                                            Instance(js_type::kTemporalPlainTime),
                                                            Instance(js_type::kTemporalPlainTime),
                                                        ];
                                                        &raw const t_567
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_564.live()
                                        },
                                    ),
                                ];
                                &raw const t_568
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_562.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_560.live());
        }
        rt::local!(date_properties, vector_string_view);
        vector_string_view::__Cr_ctor_T_494ed(
            date_properties,
            initializer_list_string_view {
                __begin_: &[
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"calendarId".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"era".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"eraYear".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"year".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"month".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"monthCode".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"day".as_ptr(),
                        __size_: 3,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"dayOfWeek".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"dayOfYear".as_ptr(),
                        __size_: 9,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"weekOfYear".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"yearOfWeek".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"daysInWeek".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"daysInMonth".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"daysInYear".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"monthsInYear".as_ptr(),
                        __size_: 12,
                        _of: std::marker::PhantomData,
                    },
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"inLeapYear".as_ptr(),
                        __size_: 10,
                        _of: std::marker::PhantomData,
                    },
                ] as *const [basic_string_view<i8, char_traits_i8>; 16]
                    as *const basic_string_view<i8, char_traits_i8>,
                __size_: 16,
            },
        );
        let _date_properties = rt::guard(date_properties);
        {
            rt::temp!(t_582, vector_ArgSpec);
            rt::temp!(t_583, vector_ArgSpec);
            let mut t_584 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_570, vector_ArgSpec);
            let mut t_585 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_571, vector_ArgSpec);
            let mut t_586 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_572, vector_ArgSpec);
            let mut t_587 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_573, vector_ArgSpec);
            let mut t_588 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_574, vector_ArgSpec);
            let mut t_589 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_575, vector_ArgSpec);
            let mut t_590 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_576, vector_ArgSpec);
            let mut t_591 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_577, vector_ArgSpec);
            let mut t_592 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_578, vector_ArgSpec);
            let mut t_593 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_579, vector_ArgSpec);
            rt::temp!(t_594, vector_ArgSpec);
            let mut t_595 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_580, vector_ArgSpec);
            let mut t_596 = rt::room!([BuiltinFunction; 14]);
            rt::temp!(t_569, vector_BuiltinFunction);
            rt::temp!(t_581, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_569.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_596 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainYearMonth".as_ptr(),
                                    __size_: 16,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainYearMonth,
                                {
                                    *t_582.p() = vector_ArgSpec::new();
                                    t_582.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainMonthDay".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainMonthDay,
                                {
                                    *t_583.p() = vector_ArgSpec::new();
                                    t_583.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_570.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_584 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_584
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_570.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_571.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_585 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_585
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_571.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_572.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_586 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDateFields".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_586
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_572.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withCalendar".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_573.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_587 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Calendar".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_587
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_573.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_574.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_588 = [
                                                    Instance(js_type::kTemporalPlainDate),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDateDifference".as_ptr(),
                                                        __size_: 22,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_588
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_574.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_575.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_589 = [
                                                    Instance(js_type::kTemporalPlainDate),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDateDifference".as_ptr(),
                                                        __size_: 22,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_589
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_575.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_576.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_590 = [Instance(js_type::kTemporalPlainDate)];
                                                &raw const t_590
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_576.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDateTime".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_577.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_591 = [Opt(Instance(js_type::kTemporalPlainTime))];
                                                &raw const t_591
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_577.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toZonedDateTime".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_578.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_592 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToZonedOptions".as_ptr(),
                                                    __size_: 22,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_592
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_578.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_579.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_593 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_593
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_579.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_594.p() = vector_ArgSpec::new();
                                    t_594.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_580.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_595 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_595
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_580.live()
                                },
                            ),
                        ];
                        &raw const t_596
                    } as *const BuiltinFunction,
                    __size_: 14,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalPlainDate,
                t_569.live(),
                {
                    vector_string_view::__Cr_ctor_T_b7b0f(t_581.p(), date_properties);
                    t_581.live()
                },
            );
        }
        {
            let mut t_602 = rt::room!([ArgSpec; 4]);
            rt::temp!(t_598, vector_ArgSpec);
            let mut t_603 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_600, vector_ArgSpec);
            let mut t_604 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_601, vector_ArgSpec);
            let mut t_605 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_599, vector_BuiltinFunction);
            rt::temp!(t_597, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_597.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.PlainDate".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalPlainDate,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_598.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_602 = [
                                    Range(1900, 2100),
                                    Range(1, 12),
                                    Range(1, 28),
                                    Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Calendar".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_602
                            } as *const ArgSpec,
                            __size_: 4,
                        },
                    );
                    t_598.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_599.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_605 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainDate,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_600.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_603 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"PlainDateString".as_ptr(),
                                                                __size_: 15,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"TemporalOverflowOptions".as_ptr(),
                                                                __size_: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_603
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_600.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_601.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_604 = [
                                                            Instance(js_type::kTemporalPlainDate),
                                                            Instance(js_type::kTemporalPlainDate),
                                                        ];
                                                        &raw const t_604
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_601.live()
                                        },
                                    ),
                                ];
                                &raw const t_605
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_599.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_597.live());
        }
        rt::local!(date_time_properties, vector_string_view);
        vector_string_view::__Cr_ctor_T_b7b0f(date_time_properties, date_properties);
        let _date_time_properties = rt::guard(date_time_properties);
        {
            rt::local!(t_606, [*const i8; 6]);
            *(t_606 as *mut *const i8) = c"hour".as_ptr();
            *(t_606 as *mut *const i8).add(1) = c"minute".as_ptr();
            *(t_606 as *mut *const i8).add(2) = c"second".as_ptr();
            *(t_606 as *mut *const i8).add(3) = c"millisecond".as_ptr();
            *(t_606 as *mut *const i8).add(4) = c"microsecond".as_ptr();
            *(t_606 as *mut *const i8).add(5) = c"nanosecond".as_ptr();
            let range_9 = initializer_list::<*const i8> { __begin_: t_606 as *const *const i8, __size_: 6 };
            for at_9 in rt::each(range_9.begin(), range_9.end()) {
                let p = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*at_9);
                vector_string_view::__Cr_push_back_T_7444b(date_time_properties, p);
            }
        }
        {
            let mut t_621 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_608, vector_ArgSpec);
            let mut t_622 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_609, vector_ArgSpec);
            let mut t_623 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_610, vector_ArgSpec);
            let mut t_624 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_611, vector_ArgSpec);
            let mut t_625 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_612, vector_ArgSpec);
            let mut t_626 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_613, vector_ArgSpec);
            let mut t_627 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_614, vector_ArgSpec);
            let mut t_628 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_615, vector_ArgSpec);
            let mut t_629 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_616, vector_ArgSpec);
            let mut t_630 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_617, vector_ArgSpec);
            rt::temp!(t_631, vector_ArgSpec);
            rt::temp!(t_632, vector_ArgSpec);
            let mut t_633 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_618, vector_ArgSpec);
            rt::temp!(t_634, vector_ArgSpec);
            let mut t_635 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_619, vector_ArgSpec);
            let mut t_636 = rt::room!([BuiltinFunction; 15]);
            rt::temp!(t_607, vector_BuiltinFunction);
            rt::temp!(t_620, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_607.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_636 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_608.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_621 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDateTimeLike".as_ptr(),
                                                        __size_: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_621
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_608.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withPlainTime".as_ptr(),
                                    __size_: 13,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_609.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_622 = [Opt(Instance(js_type::kTemporalPlainTime))];
                                                &raw const t_622
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_609.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withCalendar".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_610.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_623 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Calendar".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_623
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_610.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_611.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_624 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_624
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_611.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_612.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_625 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_625
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_612.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_613.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_626 = [
                                                    Instance(js_type::kTemporalPlainDateTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_626
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_613.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_614.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_627 = [
                                                    Instance(js_type::kTemporalPlainDateTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_627
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_614.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"round".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_615.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_628 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalRoundTo".as_ptr(),
                                                    __size_: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_628
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_615.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_616.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_629 = [Instance(js_type::kTemporalPlainDateTime)];
                                                &raw const t_629
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_616.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toZonedDateTime".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_617.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_630 = [
                                                    Enum(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TimeZone".as_ptr(),
                                                        __size_: 8,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalZonedOptions".as_ptr(),
                                                        __size_: 20,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_630
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_617.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDate".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    *t_631.p() = vector_ArgSpec::new();
                                    t_631.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainTime".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    *t_632.p() = vector_ArgSpec::new();
                                    t_632.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_618.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_633 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_633
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_618.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_634.p() = vector_ArgSpec::new();
                                    t_634.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_619.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_635 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_635
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_619.live()
                                },
                            ),
                        ];
                        &raw const t_636
                    } as *const BuiltinFunction,
                    __size_: 15,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalPlainDateTime,
                t_607.live(),
                {
                    vector_string_view::__Cr_ctor_T_b7b0f(t_620.p(), date_time_properties);
                    t_620.live()
                },
            );
        }
        {
            let mut t_642 = rt::room!([ArgSpec; 10]);
            rt::temp!(t_638, vector_ArgSpec);
            let mut t_643 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_640, vector_ArgSpec);
            let mut t_644 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_641, vector_ArgSpec);
            let mut t_645 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_639, vector_BuiltinFunction);
            rt::temp!(t_637, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_637.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.PlainDateTime".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalPlainDateTime,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_638.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_642 = [
                                    Range(1900, 2100),
                                    Range(1, 12),
                                    Range(1, 28),
                                    Opt(Range(0, 23)),
                                    Opt(Range(0, 59)),
                                    Opt(Range(0, 59)),
                                    Opt(Range(0, 999)),
                                    Opt(Range(0, 999)),
                                    Opt(Range(0, 999)),
                                    Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Calendar".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_642
                            } as *const ArgSpec,
                            __size_: 10,
                        },
                    );
                    t_638.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_639.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_645 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainDateTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_640.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_643 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"PlainDateTimeString".as_ptr(),
                                                                __size_: 19,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"TemporalOverflowOptions".as_ptr(),
                                                                __size_: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_643
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_640.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_641.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_644 = [
                                                            Instance(js_type::kTemporalPlainDateTime),
                                                            Instance(js_type::kTemporalPlainDateTime),
                                                        ];
                                                        &raw const t_644
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_641.live()
                                        },
                                    ),
                                ];
                                &raw const t_645
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_639.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_637.live());
        }
        {
            let mut t_657 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_647, vector_ArgSpec);
            let mut t_658 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_648, vector_ArgSpec);
            let mut t_659 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_649, vector_ArgSpec);
            let mut t_660 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_650, vector_ArgSpec);
            let mut t_661 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_651, vector_ArgSpec);
            let mut t_662 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_652, vector_ArgSpec);
            let mut t_663 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_653, vector_ArgSpec);
            let mut t_664 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_654, vector_ArgSpec);
            rt::temp!(t_665, vector_ArgSpec);
            let mut t_666 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_655, vector_ArgSpec);
            let mut t_667 = rt::room!([BuiltinFunction; 10]);
            rt::temp!(t_646, vector_BuiltinFunction);
            let mut t_668 = rt::room!([basic_string_view<i8, char_traits_i8>; 10]);
            rt::temp!(t_656, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_646.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_667 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainYearMonth,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_647.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_657 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalYearMonthLike".as_ptr(),
                                                        __size_: 21,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_657
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_647.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainYearMonth,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_648.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_658 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalYearMonthDurationLike".as_ptr(),
                                                        __size_: 29,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_658
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_648.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainYearMonth,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_649.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_659 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalYearMonthDurationLike".as_ptr(),
                                                        __size_: 29,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_659
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_649.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_650.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_660 = [Instance(js_type::kTemporalPlainYearMonth)];
                                                &raw const t_660
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_650.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_651.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_661 = [Instance(js_type::kTemporalPlainYearMonth)];
                                                &raw const t_661
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_651.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_652.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_662 = [Instance(js_type::kTemporalPlainYearMonth)];
                                                &raw const t_662
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_652.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDate".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_653.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_663 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalMonthDayLike".as_ptr(),
                                                    __size_: 20,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_663
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_653.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_654.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_664 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_664
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_654.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_665.p() = vector_ArgSpec::new();
                                    t_665.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_655.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_666 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_666
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_655.live()
                                },
                            ),
                        ];
                        &raw const t_667
                    } as *const BuiltinFunction,
                    __size_: 10,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalPlainYearMonth,
                t_646.live(),
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_656.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_668 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"calendarId".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"era".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"eraYear".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"year".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"month".as_ptr(),
                                        __size_: 5,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"monthCode".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"daysInMonth".as_ptr(),
                                        __size_: 11,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"daysInYear".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"monthsInYear".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"inLeapYear".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_668
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 10,
                        },
                    );
                    t_656.live()
                },
            );
        }
        {
            let mut t_674 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_670, vector_ArgSpec);
            let mut t_675 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_672, vector_ArgSpec);
            let mut t_676 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_673, vector_ArgSpec);
            let mut t_677 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_671, vector_BuiltinFunction);
            rt::temp!(t_669, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_669.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.PlainYearMonth".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalPlainYearMonth,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_670.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_674 = [Range(1900, 2100), Range(1, 12)];
                                &raw const t_674
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_670.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_671.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_677 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainYearMonth,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_672.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_675 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"PlainYearMonthString".as_ptr(),
                                                                __size_: 20,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"TemporalOverflowOptions".as_ptr(),
                                                                __size_: 23,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_675
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_672.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_673.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_676 = [
                                                            Instance(js_type::kTemporalPlainYearMonth),
                                                            Instance(js_type::kTemporalPlainYearMonth),
                                                        ];
                                                        &raw const t_676
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_673.live()
                                        },
                                    ),
                                ];
                                &raw const t_677
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_671.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_669.live());
        }
        {
            let mut t_685 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_679, vector_ArgSpec);
            let mut t_686 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_680, vector_ArgSpec);
            let mut t_687 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_681, vector_ArgSpec);
            let mut t_688 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_682, vector_ArgSpec);
            rt::temp!(t_689, vector_ArgSpec);
            let mut t_690 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_683, vector_ArgSpec);
            let mut t_691 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_678, vector_BuiltinFunction);
            let mut t_692 = rt::room!([basic_string_view<i8, char_traits_i8>; 3]);
            rt::temp!(t_684, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_678.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_691 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainMonthDay,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_679.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_685 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalMonthDayLike".as_ptr(),
                                                        __size_: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_685
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_679.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_680.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_686 = [Instance(js_type::kTemporalPlainMonthDay)];
                                                &raw const t_686
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_680.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDate".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_681.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_687 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalYearMonthLike".as_ptr(),
                                                    __size_: 21,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_687
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_681.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_682.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_688 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalToString".as_ptr(),
                                                    __size_: 16,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_688
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_682.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_689.p() = vector_ArgSpec::new();
                                    t_689.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_683.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_690 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_690
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_683.live()
                                },
                            ),
                        ];
                        &raw const t_691
                    } as *const BuiltinFunction,
                    __size_: 6,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalPlainMonthDay,
                t_678.live(),
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_684.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_692 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"calendarId".as_ptr(),
                                        __size_: 10,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"monthCode".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"day".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_692
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 3,
                        },
                    );
                    t_684.live()
                },
            );
        }
        {
            let mut t_697 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_694, vector_ArgSpec);
            let mut t_698 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_696, vector_ArgSpec);
            let mut t_699 = rt::room!([BuiltinFunction; 1]);
            rt::temp!(t_695, vector_BuiltinFunction);
            rt::temp!(t_693, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_693.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.PlainMonthDay".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalPlainMonthDay,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_694.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_697 = [Range(1, 12), Range(1, 28)];
                                &raw const t_697
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_694.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_695.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_699 = [Environment_AddTypedModel_Lambda_120::call(
                                    &raw const sig,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"from".as_ptr(),
                                        __size_: 4,
                                        _of: std::marker::PhantomData,
                                    },
                                    js_type::kTemporalPlainMonthDay,
                                    {
                                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                            t_696.p(),
                                            initializer_list::<ArgSpec> {
                                                __begin_: {
                                                    t_698 = [
                                                        Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"PlainMonthDayString".as_ptr(),
                                                            __size_: 19,
                                                            _of: std::marker::PhantomData,
                                                        }),
                                                        Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"TemporalOverflowOptions".as_ptr(),
                                                            __size_: 23,
                                                            _of: std::marker::PhantomData,
                                                        })),
                                                    ];
                                                    &raw const t_698
                                                }
                                                    as *const ArgSpec,
                                                __size_: 2,
                                            },
                                        );
                                        t_696.live()
                                    },
                                )];
                                &raw const t_699
                            } as *const BuiltinFunction,
                            __size_: 1,
                        },
                    );
                    t_695.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_693.live());
        }
        rt::local!(zoned_properties, vector_string_view);
        vector_string_view::__Cr_ctor_T_b7b0f(zoned_properties, date_time_properties);
        let _zoned_properties = rt::guard(zoned_properties);
        {
            rt::local!(t_700, [*const i8; 6]);
            *(t_700 as *mut *const i8) = c"timeZoneId".as_ptr();
            *(t_700 as *mut *const i8).add(1) = c"epochMilliseconds".as_ptr();
            *(t_700 as *mut *const i8).add(2) = c"epochNanoseconds".as_ptr();
            *(t_700 as *mut *const i8).add(3) = c"offsetNanoseconds".as_ptr();
            *(t_700 as *mut *const i8).add(4) = c"offset".as_ptr();
            *(t_700 as *mut *const i8).add(5) = c"hoursInDay".as_ptr();
            let range_10 = initializer_list::<*const i8> { __begin_: t_700 as *const *const i8, __size_: 6 };
            for at_10 in rt::each(range_10.begin(), range_10.end()) {
                let p = basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(*at_10);
                vector_string_view::__Cr_push_back_T_7444b(zoned_properties, p);
            }
        }
        {
            let mut t_716 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_702, vector_ArgSpec);
            let mut t_717 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_703, vector_ArgSpec);
            let mut t_718 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_704, vector_ArgSpec);
            let mut t_719 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_705, vector_ArgSpec);
            let mut t_720 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_706, vector_ArgSpec);
            let mut t_721 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_707, vector_ArgSpec);
            let mut t_722 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_708, vector_ArgSpec);
            let mut t_723 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_709, vector_ArgSpec);
            let mut t_724 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_710, vector_ArgSpec);
            let mut t_725 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_711, vector_ArgSpec);
            rt::temp!(t_726, vector_ArgSpec);
            let mut t_727 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_712, vector_ArgSpec);
            rt::temp!(t_728, vector_ArgSpec);
            rt::temp!(t_729, vector_ArgSpec);
            rt::temp!(t_730, vector_ArgSpec);
            rt::temp!(t_731, vector_ArgSpec);
            let mut t_732 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_713, vector_ArgSpec);
            rt::temp!(t_733, vector_ArgSpec);
            let mut t_734 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_714, vector_ArgSpec);
            let mut t_735 = rt::room!([BuiltinFunction; 19]);
            rt::temp!(t_701, vector_BuiltinFunction);
            rt::temp!(t_715, vector_string_view);
            vector_BuiltinFunction::__Cr_ctor_T_494ed(
                t_701.p(),
                initializer_list::<BuiltinFunction> {
                    __begin_: {
                        t_735 = [
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"with".as_ptr(),
                                    __size_: 4,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_702.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_716 = [
                                                    Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDateTimeLike".as_ptr(),
                                                        __size_: 20,
                                                        _of: std::marker::PhantomData,
                                                    }),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalZonedOptions".as_ptr(),
                                                        __size_: 20,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_716
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_702.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withPlainTime".as_ptr(),
                                    __size_: 13,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_703.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_717 = [Opt(Instance(js_type::kTemporalPlainTime))];
                                                &raw const t_717
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_703.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withCalendar".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_704.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_718 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Calendar".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_718
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_704.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"withTimeZone".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_705.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_719 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TimeZone".as_ptr(),
                                                    __size_: 8,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_719
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_705.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"add".as_ptr(),
                                    __size_: 3,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_706.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_720 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_720
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_706.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"subtract".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_707.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_721 = [
                                                    duration_like,
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalOverflowOptions".as_ptr(),
                                                        __size_: 23,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_721
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_707.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"until".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_708.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_722 = [
                                                    Instance(js_type::kTemporalZonedDateTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_722
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_708.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"since".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalDuration,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_709.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_723 = [
                                                    Instance(js_type::kTemporalZonedDateTime),
                                                    Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                        __data_: c"TemporalDifference".as_ptr(),
                                                        __size_: 18,
                                                        _of: std::marker::PhantomData,
                                                    })),
                                                ];
                                                &raw const t_723
                                            } as *const ArgSpec,
                                            __size_: 2,
                                        },
                                    );
                                    t_709.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"round".as_ptr(),
                                    __size_: 5,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_710.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_724 = [Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalRoundTo".as_ptr(),
                                                    __size_: 15,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_724
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_710.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"equals".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kBoolean,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_711.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_725 = [Instance(js_type::kTemporalZonedDateTime)];
                                                &raw const t_725
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_711.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"startOfDay".as_ptr(),
                                    __size_: 10,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalZonedDateTime,
                                {
                                    *t_726.p() = vector_ArgSpec::new();
                                    t_726.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"getTimeZoneTransition".as_ptr(),
                                    __size_: 21,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kUnknown,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_712.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_727 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalDirection".as_ptr(),
                                                    __size_: 17,
                                                    _of: std::marker::PhantomData,
                                                })];
                                                &raw const t_727
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_712.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toInstant".as_ptr(),
                                    __size_: 9,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalInstant,
                                {
                                    *t_728.p() = vector_ArgSpec::new();
                                    t_728.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDate".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDate,
                                {
                                    *t_729.p() = vector_ArgSpec::new();
                                    t_729.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainTime".as_ptr(),
                                    __size_: 11,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainTime,
                                {
                                    *t_730.p() = vector_ArgSpec::new();
                                    t_730.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toPlainDateTime".as_ptr(),
                                    __size_: 15,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kTemporalPlainDateTime,
                                {
                                    *t_731.p() = vector_ArgSpec::new();
                                    t_731.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toString".as_ptr(),
                                    __size_: 8,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_713.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_732 = [Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"TemporalZonedToString".as_ptr(),
                                                    __size_: 21,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_732
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_713.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toJSON".as_ptr(),
                                    __size_: 6,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    *t_733.p() = vector_ArgSpec::new();
                                    t_733.live()
                                },
                            ),
                            Environment_AddTypedModel_Lambda_120::call(
                                &raw const sig,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"toLocaleString".as_ptr(),
                                    __size_: 14,
                                    _of: std::marker::PhantomData,
                                },
                                js_type::kString,
                                {
                                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                        t_714.p(),
                                        initializer_list::<ArgSpec> {
                                            __begin_: {
                                                t_734 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                    __data_: c"Locale".as_ptr(),
                                                    __size_: 6,
                                                    _of: std::marker::PhantomData,
                                                }))];
                                                &raw const t_734
                                            } as *const ArgSpec,
                                            __size_: 1,
                                        },
                                    );
                                    t_714.live()
                                },
                            ),
                        ];
                        &raw const t_735
                    } as *const BuiltinFunction,
                    __size_: 19,
                },
            );
            Environment_AddTypedModel_Lambda_150::call(
                &raw const methods,
                js_type::kTemporalZonedDateTime,
                t_701.live(),
                {
                    vector_string_view::__Cr_ctor_T_b7b0f(t_715.p(), zoned_properties);
                    t_715.live()
                },
            );
        }
        {
            let mut t_741 = rt::room!([ArgSpec; 3]);
            rt::temp!(t_737, vector_ArgSpec);
            let mut t_742 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_739, vector_ArgSpec);
            let mut t_743 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_740, vector_ArgSpec);
            let mut t_744 = rt::room!([BuiltinFunction; 2]);
            rt::temp!(t_738, vector_BuiltinFunction);
            rt::temp!(t_736, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_223::call(
                t_736.p(),
                &raw const constructor,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.ZonedDateTime".as_ptr(),
                    __size_: 22,
                    _of: std::marker::PhantomData,
                },
                js_type::kTemporalZonedDateTime,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_737.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_741 = [
                                    Of(js_type::kBigInt),
                                    Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"TimeZone".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    }),
                                    Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"Calendar".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    })),
                                ];
                                &raw const t_741
                            } as *const ArgSpec,
                            __size_: 3,
                        },
                    );
                    t_737.live()
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_738.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_744 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"from".as_ptr(),
                                            __size_: 4,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalZonedDateTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_739.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_742 = [
                                                            Enum(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"ZonedDateTimeString".as_ptr(),
                                                                __size_: 19,
                                                                _of: std::marker::PhantomData,
                                                            }),
                                                            Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                                                __data_: c"TemporalZonedOptions".as_ptr(),
                                                                __size_: 20,
                                                                _of: std::marker::PhantomData,
                                                            })),
                                                        ];
                                                        &raw const t_742
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_739.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"compare".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kNumber,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_740.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_743 = [
                                                            Instance(js_type::kTemporalZonedDateTime),
                                                            Instance(js_type::kTemporalZonedDateTime),
                                                        ];
                                                        &raw const t_743
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 2,
                                                },
                                            );
                                            t_740.live()
                                        },
                                    ),
                                ];
                                &raw const t_744
                            } as *const BuiltinFunction,
                            __size_: 2,
                        },
                    );
                    t_738.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_736.live());
        }
        {
            rt::temp!(t_751, vector_ArgSpec);
            rt::temp!(t_752, vector_ArgSpec);
            let mut t_753 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_747, vector_ArgSpec);
            let mut t_754 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_748, vector_ArgSpec);
            let mut t_755 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_749, vector_ArgSpec);
            let mut t_756 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_750, vector_ArgSpec);
            let mut t_757 = rt::room!([BuiltinFunction; 6]);
            rt::temp!(t_746, vector_BuiltinFunction);
            rt::temp!(t_758, vector_string_view);
            rt::temp!(t_745, BuiltinGlobal);
            Environment_AddTypedModel_Lambda_233::call(
                t_745.p(),
                &raw const ns,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"Temporal.Now".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_BuiltinFunction::__Cr_ctor_T_494ed(
                        t_746.p(),
                        initializer_list::<BuiltinFunction> {
                            __begin_: {
                                t_757 = [
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"instant".as_ptr(),
                                            __size_: 7,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalInstant,
                                        {
                                            *t_751.p() = vector_ArgSpec::new();
                                            t_751.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"timeZoneId".as_ptr(),
                                            __size_: 10,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kString,
                                        {
                                            *t_752.p() = vector_ArgSpec::new();
                                            t_752.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"plainDateISO".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainDate,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_747.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_753 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"TimeZone".as_ptr(),
                                                            __size_: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_753
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_747.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"plainTimeISO".as_ptr(),
                                            __size_: 12,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_748.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_754 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"TimeZone".as_ptr(),
                                                            __size_: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_754
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_748.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"plainDateTimeISO".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalPlainDateTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_749.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_755 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"TimeZone".as_ptr(),
                                                            __size_: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_755
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_749.live()
                                        },
                                    ),
                                    Environment_AddTypedModel_Lambda_120::call(
                                        &raw const sig,
                                        basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"zonedDateTimeISO".as_ptr(),
                                            __size_: 16,
                                            _of: std::marker::PhantomData,
                                        },
                                        js_type::kTemporalZonedDateTime,
                                        {
                                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                                t_750.p(),
                                                initializer_list::<ArgSpec> {
                                                    __begin_: {
                                                        t_756 = [Opt(Enum(basic_string_view::<i8, char_traits_i8> {
                                                            __data_: c"TimeZone".as_ptr(),
                                                            __size_: 8,
                                                            _of: std::marker::PhantomData,
                                                        }))];
                                                        &raw const t_756
                                                    }
                                                        as *const ArgSpec,
                                                    __size_: 1,
                                                },
                                            );
                                            t_750.live()
                                        },
                                    ),
                                ];
                                &raw const t_757
                            } as *const BuiltinFunction,
                            __size_: 6,
                        },
                    );
                    t_746.live()
                },
                {
                    *t_758.p() = vector_string_view::new();
                    t_758.live()
                },
            );
            Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_745.live());
        }
        // --- Intl.Locale (row 13)
        // ---------------------------------------------------

        // Fuzzilli: jsIntlLocale and jsIntlLocaleConstructor.
        {
            let mut list = vector_BuiltinFunction::new();
            let _list_5 = rt::guard(&raw mut list);
            {
                rt::local!(t_759, [*const i8; 5]);
                *(t_759 as *mut *const i8) = c"getCalendars".as_ptr();
                *(t_759 as *mut *const i8).add(1) = c"getCollations".as_ptr();
                *(t_759 as *mut *const i8).add(2) = c"getHourCycles".as_ptr();
                *(t_759 as *mut *const i8).add(3) = c"getNumberingSystems".as_ptr();
                *(t_759 as *mut *const i8).add(4) = c"getTimeZones".as_ptr();
                let range_11 = initializer_list::<*const i8> { __begin_: t_759 as *const *const i8, __size_: 5 };
                for name in rt::values(range_11.begin(), range_11.end()) {
                    vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                        &raw mut list,
                        &mut Environment_AddTypedModel_Lambda_120::call(
                            &raw const sig,
                            basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
                            js_type::kArray,
                            &mut rt::scoped(vector_ArgSpec::new()).0,
                        ),
                    );
                }
            }
            vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                &raw mut list,
                &mut Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"getTextInfo".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kObject,
                    &mut rt::scoped(vector_ArgSpec::new()).0,
                ),
            );
            vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                &raw mut list,
                &mut Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"getWeekInfo".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kObject,
                    &mut rt::scoped(vector_ArgSpec::new()).0,
                ),
            );
            vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                &raw mut list,
                &mut Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"maximize".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIntlLocale,
                    &mut rt::scoped(vector_ArgSpec::new()).0,
                ),
            );
            vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                &raw mut list,
                &mut Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"minimize".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIntlLocale,
                    &mut rt::scoped(vector_ArgSpec::new()).0,
                ),
            );
            vector_BuiltinFunction::__Cr_push_back_T_6da8b(
                &raw mut list,
                &mut Environment_AddTypedModel_Lambda_120::call(
                    &raw const sig,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"toString".as_ptr(),
                        __size_: 8,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kString,
                    &mut rt::scoped(vector_ArgSpec::new()).0,
                ),
            );
            {
                rt::temp!(t_761, vector_BuiltinFunction);
                let mut t_762 = rt::room!([basic_string_view<i8, char_traits_i8>; 11]);
                rt::temp!(t_760, vector_string_view);
                *t_761.p() = vector_BuiltinFunction::__Cr_new_T_8c437(&raw mut list);
                Environment_AddTypedModel_Lambda_150::call(&raw const methods, js_type::kIntlLocale, t_761.live(), {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_760.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_762 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"baseName".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"calendar".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"caseFirst".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"collation".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"hourCycle".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"language".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"numberingSystem".as_ptr(),
                                        __size_: 15,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"numeric".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"region".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"script".as_ptr(),
                                        __size_: 6,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"variants".as_ptr(),
                                        __size_: 8,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_762
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 11,
                        },
                    );
                    t_760.live()
                });
            }
            {
                let mut t_765 = rt::room!([ArgSpec; 2]);
                rt::temp!(t_764, vector_ArgSpec);
                rt::temp!(t_766, vector_BuiltinFunction);
                rt::temp!(t_763, BuiltinGlobal);
                Environment_AddTypedModel_Lambda_223::call(
                    t_763.p(),
                    &raw const constructor,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"Intl.Locale".as_ptr(),
                        __size_: 11,
                        _of: std::marker::PhantomData,
                    },
                    js_type::kIntlLocale,
                    {
                        vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                            t_764.p(),
                            initializer_list::<ArgSpec> {
                                __begin_: {
                                    t_765 = [
                                        Enum(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"Locale".as_ptr(),
                                            __size_: 6,
                                            _of: std::marker::PhantomData,
                                        }),
                                        Opt(Options(basic_string_view::<i8, char_traits_i8> {
                                            __data_: c"IntlLocaleOptions".as_ptr(),
                                            __size_: 17,
                                            _of: std::marker::PhantomData,
                                        })),
                                    ];
                                    &raw const t_765
                                } as *const ArgSpec,
                                __size_: 2,
                            },
                        );
                        t_764.live()
                    },
                    {
                        *t_766.p() = vector_BuiltinFunction::new();
                        t_766.live()
                    },
                );
                Environment_AddTypedModel_Lambda_184::call(&raw const declare, t_763.live());
            }
        }
        // --- d8 shell APIs (gap item 18): signatures for discovered paths ---------

        // d8-test.cc checks these arguments. Fuzzilli: V8CommonProfile.swift,
        // V8InterceptorObjectGenerator and V8AccessCheckedObjectGenerator.
        {
            let mut t_768 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_767, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"AccessPolicy".as_ptr(),
                    __size_: 12,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_767.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_768 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"same-context".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"security-token".as_ptr(),
                                        __size_: 14,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_768
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_767.live()
                },
            );
        }
        {
            let mut t_770 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_769, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8.test".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"createInterceptorObject".as_ptr(),
                    __size_: 23,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_769.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_770 = [Callback(1)];
                                &raw const t_770
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_769.live()
                },
            );
        }
        {
            let mut t_772 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_771, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8.test".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"createAccessCheckedObject".as_ptr(),
                    __size_: 25,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_771.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_772 = [Enum(basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"AccessPolicy".as_ptr(),
                                    __size_: 12,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t_772
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_771.live()
                },
            );
        }
        {
            let mut t_774 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_773, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8.test".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"createAccessCheckedInterceptorObject".as_ptr(),
                    __size_: 36,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_773.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_774 = [
                                    Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"AccessPolicy".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                    Callback(1),
                                ];
                                &raw const t_774
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_773.live()
                },
            );
        }
        {
            let mut t_776 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_775, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"d8.test".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"setAccessPolicy".as_ptr(),
                    __size_: 15,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kNullish,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_775.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_776 = [
                                    Of(js_type::kObject),
                                    Enum(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"AccessPolicy".as_ptr(),
                                        __size_: 12,
                                        _of: std::marker::PhantomData,
                                    }),
                                ];
                                &raw const t_776
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_775.live()
                },
            );
        }
        {
            let mut t_777 = rt::room!([*const i8; 4]);
            *(&raw mut t_777 as *mut *const i8) = c"createExternalizableString".as_ptr();
            *(&raw mut t_777 as *mut *const i8).add(1) = c"createExternalizableTwoByteString".as_ptr();
            *(&raw mut t_777 as *mut *const i8).add(2) = c"externalizeString".as_ptr();
            *(&raw mut t_777 as *mut *const i8).add(3) = c"isOneByteString".as_ptr();
            let range_12 = initializer_list::<*const i8> { __begin_: &raw mut t_777 as *const *const i8, __size_: 4 };
            for name in rt::values(range_12.begin(), range_12.end()) {
                {
                    let mut t_779 = rt::room!([ArgSpec; 1]);
                    rt::temp!(t_778, vector_ArgSpec);
                    Environment_AddTypedModel_Lambda_253::call(
                        &raw const discovered,
                        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(name),
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: rt::EMPTY.as_ptr(),
                            __size_: 0,
                            _of: std::marker::PhantomData,
                        },
                        false,
                        js_type::kUnknown,
                        {
                            vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                                t_778.p(),
                                initializer_list::<ArgSpec> {
                                    __begin_: {
                                        t_779 = [Of(js_type::kString)];
                                        &raw const t_779
                                    } as *const ArgSpec,
                                    __size_: 1,
                                },
                            );
                            t_778.live()
                        },
                    );
                }
            }
        }
        // --- WebAssembly JS API objects (section (d), row 14) ---------------------

        // Fuzzilli: jsWebAssembly and its descriptors. The descriptors need some
        // keys, and the values follow the descriptor.
        {
            let mut t_781 = rt::room!([basic_string_view<i8, char_traits_i8>; 2]);
            rt::temp!(t_780, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WasmTableElement".as_ptr(),
                    __size_: 16,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_780.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_781 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"anyfunc".as_ptr(),
                                        __size_: 7,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"externref".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_781
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 2,
                        },
                    );
                    t_780.live()
                },
            );
        }
        {
            let mut t_783 = rt::room!([basic_string_view<i8, char_traits_i8>; 4]);
            rt::temp!(t_782, vector_string_view);
            Environment_AddTypedModel_Lambda_244::call(
                &raw const enums,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WasmGlobalType".as_ptr(),
                    __size_: 14,
                    _of: std::marker::PhantomData,
                },
                {
                    vector_string_view::__Cr_ctor_T_494ed(
                        t_782.p(),
                        initializer_list_string_view {
                            __begin_: {
                                t_783 = [
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"i32".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"f32".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"f64".as_ptr(),
                                        __size_: 3,
                                        _of: std::marker::PhantomData,
                                    },
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"externref".as_ptr(),
                                        __size_: 9,
                                        _of: std::marker::PhantomData,
                                    },
                                ];
                                &raw const t_783
                            } as *const basic_string_view<i8, char_traits_i8>,
                            __size_: 4,
                        },
                    );
                    t_782.live()
                },
            );
        }
        {
            rt::temp!(t_784, OptionsBag);
            let v_785 = t_784.p();
            (*v_785).name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmMemoryDescriptor".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            };
            let t_786: [OptionKey; 3] = [
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"initial".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Range(0, 2),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"maximum".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Range(2, 8),
                    required: false,
                },
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"shared".as_ptr(),
                        __size_: 6,
                        _of: std::marker::PhantomData,
                    },
                    value: Of(js_type::kBoolean),
                    required: false,
                },
            ];
            vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                &raw mut (*v_785).keys,
                initializer_list::<OptionKey> { __begin_: &raw const t_786 as *const OptionKey, __size_: 3 },
            );
            (*v_785).min_keys = 0;
            vector_OptionsBag::push_back_OptionsBag_ref(&raw mut (*this).options_, t_784.live());
        }
        {
            rt::temp!(t_787, OptionsBag);
            let v_788 = t_787.p();
            (*v_788).name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmTableDescriptor".as_ptr(),
                __size_: 19,
                _of: std::marker::PhantomData,
            };
            let t_789: [OptionKey; 3] = [
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"element".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Enum(basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WasmTableElement".as_ptr(),
                        __size_: 16,
                        _of: std::marker::PhantomData,
                    }),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"initial".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Range(0, 4),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"maximum".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Range(4, 8),
                    required: false,
                },
            ];
            vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                &raw mut (*v_788).keys,
                initializer_list::<OptionKey> { __begin_: &raw const t_789 as *const OptionKey, __size_: 3 },
            );
            (*v_788).min_keys = 0;
            vector_OptionsBag::push_back_OptionsBag_ref(&raw mut (*this).options_, t_787.live());
        }
        {
            rt::temp!(t_790, OptionsBag);
            let v_791 = t_790.p();
            (*v_791).name = basic_string_view::<i8, char_traits_i8> {
                __data_: c"WasmGlobalDescriptor".as_ptr(),
                __size_: 20,
                _of: std::marker::PhantomData,
            };
            let t_792: [OptionKey; 2] = [
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"value".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                    value: Enum(basic_string_view::<i8, char_traits_i8> {
                        __data_: c"WasmGlobalType".as_ptr(),
                        __size_: 14,
                        _of: std::marker::PhantomData,
                    }),
                    required: true,
                },
                OptionKey {
                    key: basic_string_view::<i8, char_traits_i8> {
                        __data_: c"mutable".as_ptr(),
                        __size_: 7,
                        _of: std::marker::PhantomData,
                    },
                    value: Of(js_type::kBoolean),
                    required: false,
                },
            ];
            vector_OptionKey::__Cr_ctor_T_8ffb9::<57>(
                &raw mut (*v_791).keys,
                initializer_list::<OptionKey> { __begin_: &raw const t_792 as *const OptionKey, __size_: 2 },
            );
            (*v_791).min_keys = 0;
            vector_OptionsBag::push_back_OptionsBag_ref(&raw mut (*this).options_, t_790.live());
        }
        {
            let mut t_794 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_793, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WebAssembly.Memory".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_793.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_794 = [Options(basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"WasmMemoryDescriptor".as_ptr(),
                                    __size_: 20,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t_794
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_793.live()
                },
            );
        }
        {
            let mut t_796 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_795, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WebAssembly.Table".as_ptr(),
                    __size_: 17,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_795.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_796 = [Options(basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"WasmTableDescriptor".as_ptr(),
                                    __size_: 19,
                                    _of: std::marker::PhantomData,
                                })];
                                &raw const t_796
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_795.live()
                },
            );
        }
        {
            let mut t_798 = rt::room!([ArgSpec; 2]);
            rt::temp!(t_797, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WebAssembly.Global".as_ptr(),
                    __size_: 18,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: rt::EMPTY.as_ptr(),
                    __size_: 0,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kObject,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_797.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_798 = [
                                    Options(basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"WasmGlobalDescriptor".as_ptr(),
                                        __size_: 20,
                                        _of: std::marker::PhantomData,
                                    }),
                                    Opt(Of(js_type::kNumber)),
                                ];
                                &raw const t_798
                            } as *const ArgSpec,
                            __size_: 2,
                        },
                    );
                    t_797.live()
                },
            );
        }
        {
            let mut t_800 = rt::room!([ArgSpec; 1]);
            rt::temp!(t_799, vector_ArgSpec);
            Environment_AddTypedModel_Lambda_253::call(
                &raw const discovered,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"WebAssembly".as_ptr(),
                    __size_: 11,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"validate".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
                false,
                js_type::kBoolean,
                {
                    vector_ArgSpec::__Cr_ctor_T_8ffb9::<34>(
                        t_799.p(),
                        initializer_list::<ArgSpec> {
                            __begin_: {
                                t_800 = [Instance(js_type::kTypedArray)];
                                &raw const t_800
                            } as *const ArgSpec,
                            __size_: 1,
                        },
                    );
                    t_799.live()
                },
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_120 {
    pub this_: *mut Environment,
}

impl Environment_AddTypedModel_Lambda_120 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        result: JsType,
        params: *mut vector_ArgSpec,
    ) -> BuiltinFunction {
        let mut f = BuiltinFunction::new();
        f.name = name;
        f.result = result;
        let mut optional = false;
        for i in 0..vector_ArgSpec::size(params) {
            let p = vector_ArgSpec::op_index(params, i) as *const ArgSpec;
            if i < 3 {
                *(&raw mut f.args as *mut JsType).add(i) = CoarseType(p);
            }
            optional = optional || (*p).optional;
            if !optional {
                f.min_args = f.min_args.wrapping_add(1);
            }
            f.max_args = f.max_args.wrapping_add(if (*p).rest { 2 } else { 1 });
        }
        f.params = Environment::KeepParams((*this).this_, &mut rt::scoped(vector_ArgSpec::__Cr_new_T_8c437(params)).0);
        f
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_140 {
    pub this_: *mut Environment,
}

impl Environment_AddTypedModel_Lambda_140 {
    #[inline]
    pub unsafe fn call(this: *const Self, type_: JsType) -> *mut BuiltinType {
        for t in rt::each(
            vector_BuiltinType::begin(&raw mut (*(*this).this_).types_).__i_,
            vector_BuiltinType::end(&raw mut (*(*this).this_).types_).__i_,
        ) {
            if (*t).type_ == type_ {
                return t;
            }
        }
        vector_BuiltinType::push_back_BuiltinType_ref(
            &raw mut (*(*this).this_).types_,
            &mut rt::scoped(BuiltinType {
                type_,
                methods: vector_BuiltinFunction::new(),
                properties: vector_string_view::new(),
                writable: vector_string_view::new(),
            })
            .0,
        );
        vector_BuiltinType::back(&raw mut (*(*this).this_).types_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_150 {
    pub type_of: *mut Environment_AddTypedModel_Lambda_140,
}

impl Environment_AddTypedModel_Lambda_150 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        type_: JsType,
        list: *mut vector_BuiltinFunction,
        properties: *mut vector_string_view,
    ) {
        let t = Environment_AddTypedModel_Lambda_140::call((*this).type_of, type_);
        for f in rt::each(vector_BuiltinFunction::begin(list).__i_, vector_BuiltinFunction::end(list).__i_) {
            let mut replaced = false;
            for old in rt::each(
                vector_BuiltinFunction::begin(&raw mut (*t).methods).__i_,
                vector_BuiltinFunction::end(&raw mut (*t).methods).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*old).name, (*f).name) {
                    *old = *f;
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                vector_BuiltinFunction::__Cr_push_back_T_e0fab(&raw mut (*t).methods, f);
            }
        }
        for p in rt::values(vector_string_view::begin(properties).__i_, vector_string_view::end(properties).__i_) {
            if __Cr_op_eq_T_T_bc68b::<basic_string_view<i8, char_traits_i8>>(
                find_d83f(
                    vector_string_view::begin(&raw mut (*t).properties),
                    vector_string_view::end(&raw mut (*t).properties),
                    &raw const p,
                ),
                vector_string_view::end(&raw mut (*t).properties),
            ) {
                vector_string_view::__Cr_push_back_T_7444b(&raw mut (*t).properties, p);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_173 {
    pub this_: *mut Environment,
}

impl Environment_AddTypedModel_Lambda_173 {
    #[inline]
    pub unsafe fn call(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> *mut BuiltinGlobal {
        for g in rt::each(
            vector_BuiltinGlobal::begin(&raw mut (*(*this).this_).globals_).__i_,
            vector_BuiltinGlobal::end(&raw mut (*(*this).this_).globals_).__i_,
        ) {
            if op_eq_i8_char_traits_i8_1((*g).name, name) {
                return g;
            }
        }
        std::ptr::null_mut::<BuiltinGlobal>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_184 {
    pub this_: *mut Environment,
    pub global: *mut Environment_AddTypedModel_Lambda_173,
}

impl Environment_AddTypedModel_Lambda_184 {
    #[inline]
    pub unsafe fn call(this: *const Self, g: *mut BuiltinGlobal) {
        if !(*g).params.empty() {
            let mut f = BuiltinFunction::new();
            f.name = (*g).name;
            f.min_args = (*g).min_args;
            f.max_args = (*g).max_args;
            f.result = (*g).instance_type;
            f.params = (*g).params;
            vector_DiscoveredSignatureEntry::__Cr_push_back_T_6da8b(
                &raw mut (*(*this).this_).discovered_signatures_,
                &mut Environment_DiscoveredSignatureEntry {
                    path: (*g).name,
                    member: basic_string_view::<i8, char_traits_i8>::new(),
                    prototype: false,
                    function: f,
                },
            );
        }
        let old = Environment_AddTypedModel_Lambda_173::call((*this).global, (*g).name);
        if old.is_null() {
            vector_BuiltinGlobal::push_back_BuiltinGlobal_ref(&raw mut (*(*this).this_).globals_, g);
            return;
        }
        if !(*g).params.empty() {
            (*old).params = (*g).params;
            (*old).min_args = (*g).min_args;
            (*old).max_args = (*g).max_args;
        }
        for f in rt::each(
            vector_BuiltinFunction::begin(&raw mut (*g).static_methods).__i_,
            vector_BuiltinFunction::end(&raw mut (*g).static_methods).__i_,
        ) {
            let mut replaced = false;
            for m in rt::each(
                vector_BuiltinFunction::begin(&raw mut (*old).static_methods).__i_,
                vector_BuiltinFunction::end(&raw mut (*old).static_methods).__i_,
            ) {
                if op_eq_i8_char_traits_i8_1((*m).name, (*f).name) {
                    *m = *f;
                    replaced = true;
                    break;
                }
            }
            if !replaced {
                vector_BuiltinFunction::__Cr_push_back_T_e0fab(&raw mut (*old).static_methods, f);
            }
        }
        for p in rt::values(
            vector_string_view::begin(&raw mut (*g).static_properties).__i_,
            vector_string_view::end(&raw mut (*g).static_properties).__i_,
        ) {
            vector_string_view::__Cr_push_back_T_7444b(&raw mut (*old).static_properties, p);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_223 {
    pub sig: *mut Environment_AddTypedModel_Lambda_120,
}

impl Environment_AddTypedModel_Lambda_223 {
    #[inline]
    pub unsafe fn call(
        ret: *mut BuiltinGlobal,
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        instance: JsType,
        params: *mut vector_ArgSpec,
        statics: *mut vector_BuiltinFunction,
    ) {
        let f = Environment_AddTypedModel_Lambda_120::call(
            (*this).sig,
            name,
            instance,
            &mut rt::scoped(vector_ArgSpec::__Cr_new_T_8c437(params)).0,
        );
        *ret = BuiltinGlobal {
            name,
            type_: js_type::kClass,
            constructible: true,
            instance_type: instance,
            min_args: f.min_args,
            max_args: f.max_args,
            static_methods: vector_BuiltinFunction::__Cr_new_T_8c437(statics),
            static_properties: vector_string_view::new(),
            params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d(),
        };
        let _g = rt::guard(ret);
        (*ret).params = f.params;
        core::mem::forget(_g);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_233 {
    pub _empty: u8,
}

impl Environment_AddTypedModel_Lambda_233 {
    #[inline]
    pub unsafe fn call(
        ret: *mut BuiltinGlobal,
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        statics: *mut vector_BuiltinFunction,
        properties: *mut vector_string_view,
    ) {
        *ret = BuiltinGlobal {
            name,
            type_: js_type::kObject,
            constructible: false,
            instance_type: js_type::kObject,
            min_args: 0,
            max_args: 0,
            static_methods: vector_BuiltinFunction::__Cr_new_T_8c437(statics),
            static_properties: vector_string_view::__Cr_new_T_8c437(properties),
            params: __Cr_span_af3c9::<ArgSpec, *const ArgSpec>::__Cr_new_3936d(),
        };
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_244 {
    pub this_: *mut Environment,
}

impl Environment_AddTypedModel_Lambda_244 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        values: *mut vector_string_view,
    ) {
        vector_EnumList::push_back_EnumList_ref(
            &raw mut (*(*this).this_).enums_,
            &mut rt::scoped(EnumList { name, values: vector_string_view::__Cr_new_T_8c437(values) }).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_248 {
    pub this_: *mut Environment,
}

impl Environment_AddTypedModel_Lambda_248 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        name: basic_string_view<i8, char_traits_i8>,
        keys: *mut vector_OptionKey,
        min_keys: i32,
    ) {
        vector_OptionsBag::push_back_OptionsBag_ref(
            &raw mut (*(*this).this_).options_,
            &mut rt::scoped(OptionsBag { name, keys: vector_OptionKey::__Cr_new_T_8c437(keys), min_keys }).0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Environment_AddTypedModel_Lambda_253 {
    pub this_: *mut Environment,
    pub sig: *mut Environment_AddTypedModel_Lambda_120,
}

impl Environment_AddTypedModel_Lambda_253 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        path: basic_string_view<i8, char_traits_i8>,
        member: basic_string_view<i8, char_traits_i8>,
        prototype: bool,
        result: JsType,
        params: *mut vector_ArgSpec,
    ) {
        vector_DiscoveredSignatureEntry::__Cr_push_back_T_6da8b(
            &raw mut (*(*this).this_).discovered_signatures_,
            &mut Environment_DiscoveredSignatureEntry {
                path,
                member,
                prototype,
                function: Environment_AddTypedModel_Lambda_120::call(
                    (*this).sig,
                    member,
                    result,
                    &mut rt::scoped(vector_ArgSpec::__Cr_new_T_8c437(params)).0,
                ),
            },
        );
    }
}

pub static Environment_AddTypedModel_kGet: rt::Const<[*const i8; 11]> = rt::Const::new([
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

pub static Environment_AddTypedModel_kSet: rt::Const<[*const i8; 11]> = rt::Const::new([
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
pub struct Environment_AddTypedModel_Lambda_707 {
    pub _empty: u8,
}

impl Environment_AddTypedModel_Lambda_707 {
    #[inline]
    pub unsafe fn call(this: *const Self, f: *const BuiltinFunction) -> bool {
        op_eq_i8_char_traits_i8_1(
            (*f).name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"reject".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        )
    }
}

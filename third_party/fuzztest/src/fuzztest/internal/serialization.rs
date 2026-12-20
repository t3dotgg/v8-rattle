// Copyright 2022 Google LLC
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      http://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/fuzztest/src/fuzztest/internal/serialization.cc, third_party/fuzztest/src/fuzztest/internal/serialization.h

use crate::imports::{simple_atod, str_append, str_append_with_b, str_cat};
use crate::include::v8_maybe;
use crate::include::v8_maybe::Destroy;
use crate::lib::absl::strings::internal::str_format::bind::{FormatSpecTemplate, FormatSpecTemplate2, FormatSpecTemplate3};
use crate::lib::absl::strings::numbers::simple_atoi;
use crate::lib::absl::strings::str_cat::AlphaNum;
use crate::lib::absl::strings::str_format::str_append_format;
use crate::lib::absl::types::span::Span;
use crate::lib::array::array;
use crate::lib::ctype::{isalnum, isprint, isspace};
use crate::lib::iterator::__wrap_iter;
use crate::lib::limits::MAX_DIGITS10_F64_STATIC;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalI32Tuple, OptionalI32TupleBool, OptionalI32TupleU8, OptionalI32Vector, OptionalI32VectorTuple,
    OptionalIRObject, OptionalStringBasicString, OptionalStringTupleI8, OptionalStringTupleString, OptionalU16,
    OptionalU8Vector, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI32OptionalBool, TupleI32OptionalI32, TupleI32OptionalI32Optional,
    TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TupleOptional_2, apply_4, apply_move_3,
    apply_move_ref, tuple_16, tuple_1_3,
};
use crate::lib::type_traits::{
    CallWith16Inner, CallWith2Ops, CallWith3Inner, CallWith4Inner, CallWith4Ops, CallWithArgs, CallWithArgsAndArgs,
    CallWithAs, integral_constant,
};
use crate::lib::variant::{
    AccessBase, GetAltElementOfImplCorpusType, ImplUsize, UnionStringBasicString, __copy_constructor, get_if_2,
    get_mut_2, get_mut_monostate, holds_alternative, monostate, variant,
};
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::heap::memory_pool::ConstructMove;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    str_append_format_f64, str_append_format_i8, str_append_format_str,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32VectorI32, TupleStringBasicStringI8, TupleStringBasicStringString,
};
use crate::test_::unittests::copies::lib::variant::{TraitsF64, UnionMonostateAvailable};
use crate::third_party::fuzztest::src::fuzztest::domain_core::ApplyIndex;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::Apply;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::FromCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::ToCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    Call, CallWith15I_2, CallWith3I, CallWith3I_3, CallWithIs, CallWithIsAndIs, Call_2, apply_index_1,
    apply_index_16_3, apply_index_4_3,
};

// Simple intermediate representation object and ParseInput/SerializeInput
// functions for it.
//
// The serialization format follows the Text format for Protocol Buffers of the
// `IRObject` message, with the following message definition:
//
// message IRObject {
//   oneof value {
//     uint64 i = 1;
//     double d = 2;
//     bytes s = 3;
//   }
//   repeated IRObject sub = 4;
// }
//
// The protobuf definition does not allow putting `sub` in the oneof because it
// is repeated, but the C++ type enforces the invariant that only one field is
// set.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObject {
    pub value: variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
}

impl IRObject {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self) {
        variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::construct_copy(
            &raw mut (*this).value,
            &raw const (*other).value,
        );
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::construct_move(
            &raw mut (*this).value,
            &raw mut (*other).value,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::destroy(&raw mut (*this).value);
    }
}

rt::forward!(IRObject as ConstructMove<*const IRObject, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *const Self) = Self::construct_copy);
rt::forward!(IRObject as ConstructMove<*mut IRObject, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(IRObject as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl IRObject {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::new() }
    }

    #[inline]
    pub unsafe fn with_v_bool(v: bool) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v_i8(v: i8) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v(v: usize) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v_2(v: i32) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    /// Sets this node have the Scalar type T, and returns a mutable reference to
    /// the value.
    #[inline]
    pub unsafe fn mutable_scalar<T: Copy, const N: usize, U: Copy>(this: *mut Self) -> *mut T
    where
        variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>: Emplace<T, N>,
        AccessBase: GetAltElementOfImplCorpusType<ImplUsize, N, T, *mut ImplUsize, U, (), ()>,
    {
        if !holds_alternative::<*const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, N>(
            &raw const (*this).value,
        ) {
            <variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as Emplace<T, N>>::emplace(
                &raw mut (*this).value,
            );
        }
        get_mut_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, T, N, *mut ImplUsize, U>(
            &raw mut (*this).value,
        )
    }

    /// Conversion functions to map IRObject to/from corpus values.
    /// Corpus types have restrictions.
    /// They must be one of:
    ///  - A scalar (integer, floating, string).
    ///  - A dynamic container (eg std::vector), where the inner type is also
    ///    supported.
    ///  - A tuple-like, where the inner types are supported.
    ///  - A std::variant, where the inner types are supported.
    ///  - A monostate object.
    ///  - A protobuf message object.
    ///  - An IRObject itself.
    #[inline]
    pub unsafe fn from_corpus<T: Copy>(ret: *mut Self, value: T)
    where
        Self: New<T>,
    {
        *ret = <Self as New<T>>::new(value);
    }

    #[inline]
    pub unsafe fn from_corpus_2<T: Copy>(ret: *mut Self, value: *const T)
    where
        *mut Self: Apply<FromCorpusClosure<T>, *const T, 0>,
    {
        // Must be a tuple like object.
        <*mut Self as Apply<FromCorpusClosure<T>, *const T, 0>>::apply(
            ret,
            &mut FromCorpusClosure::<T> { _empty: 0, _of: std::marker::PhantomData },
            value,
        );
    }

    #[inline]
    pub unsafe fn from_corpus_vector<T: Copy>(ret: *mut Self, value: *const vector<T, allocator<T>>)
    where
        Self: New<T>,
    {
        *ret = Self::new();
        let _obj = rt::guard(ret);
        let v = Self::mutable_subs(ret);
        vector::<Self, allocator<Self>>::reserve_3(v, vector::<T, allocator<T>>::size(value));
        for elem in rt::each(vector::<T, allocator<T>>::begin(value).__i, vector::<T, allocator<T>>::end(value).__i) {
            {
                rt::temp!(t, Self);
                Self::from_corpus::<T>(t.p(), *elem);
                vector::<Self, allocator<Self>>::push_back_move_2(v, t.live());
            }
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn to_corpus<T: Copy, const N: usize, U: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
    ) where
        U: rt::Destroy,
        *mut U: ApplyIndex<IRObjectToCorpusClosure_2<T>, N, (), (), (), (), (), (), ()>,
        *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>:
            Apply<IRObjectToCorpusClosure<T>, *mut U, 0>,
    {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != N
        {
            *ret = optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::from_nullopt_t(NULLOPT);
            return;
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts = rt::room::<U>();
        <*mut U as ApplyIndex<IRObjectToCorpusClosure_2<T>, N, (), (), (), (), (), (), ()>>::apply_index(
            &raw mut parts,
            IRObjectToCorpusClosure_2::<T> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        let _parts = rt::guard(&raw mut parts);
        <*mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>> as Apply<
            IRObjectToCorpusClosure<T>,
            *mut U,
            0,
        >>::apply(
            ret, &mut IRObjectToCorpusClosure::<T> { _empty: 0, _of: std::marker::PhantomData }, &raw mut parts
        );
    }

    #[inline]
    pub unsafe fn to_corpus_vector<T: Copy>(
        ret: *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
        this: *const Self,
    ) where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        SplitBufferConstructTransaction<T, allocator<T>, __split_buffer<T>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: ToCorpus<T>,
    {
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems) {
            *ret = optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(vector<T, allocator<T>>, out = vector::<T, allocator<T>>::new());
        let range = optional::<Span<Self>>::deref_mut_2(&raw mut elems);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut inner = <Self as ToCorpus<T>>::to_corpus(elem);
            if inner.to_bool() {
                vector::<T, allocator<T>>::insert(
                    &raw mut out,
                    __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end_mut(&raw mut out)),
                    optional::<T>::deref_move(&raw mut inner),
                );
            } else {
                *ret = optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
        }
        *ret = optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_v(&raw mut out);
    }

    #[inline]
    pub unsafe fn visit<F: Copy>(this: *const Self, visitor: *mut F)
    where
        *mut F: Visit,
    {
        <*mut F as Visit>::visit(visitor, &raw const (*this).value);
    }

    #[inline]
    pub unsafe fn with_v_u8(v: u8) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v_u32(v: u32) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v_u16(v: u16) -> Self {
        Self {
            value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg::<usize, usize>(
                v as usize,
            ),
        }
    }

    #[inline]
    pub unsafe fn with_v_f64(v: f64) -> Self {
        Self { value: variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg_f64(v) }
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        v: *mut variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    ) {
        variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::construct_move(
            &raw mut (*this).value,
            v,
        );
    }

    /// Returns true if it has subs, false otherwise.
    #[inline]
    pub unsafe fn has_subs(this: *const Self) -> bool {
        holds_alternative::<*const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, 4>(
            &raw const (*this).value,
        )
    }

    /// Accessors for scalars to simplify their use, and hide conversions when
    /// needed.
    /// Returns optional<T>, except when T is std::string it returns
    /// std::optional<absl::string_view> to avoid a copy.
    #[inline]
    pub unsafe fn get_scalar_bool(this: *const Self) -> optional<bool> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<bool>::from_v(*i != 0) } else { optional::<bool>::from_nullopt_t_bool(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_i8(this: *const Self) -> optional<i8> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<i8>::from_v(*i as i8) } else { optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_f64(this: *const Self) -> optional<f64> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, f64, 2>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<f64>::from_v(*i) } else { optional::<f64>::from_nullopt_t_f64(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_element_of_impl_corpus_type(this: *const Self) -> optional<usize> {
        let mut inner = Self::get_scalar_usize(this);
        if inner.to_bool() {
            optional::<usize>::from_v(*optional::<usize>::deref_mut(&raw mut inner))
        } else {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn get_scalar_i32(this: *const Self) -> optional<i32> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() {
            optional::<i32>::from_v(*i as i32)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn get_scalar_string(this: *const Self) -> optional<string_view> {
        let mut out = optional::<string_view>::new();
        let s = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, string, 3>(
            &raw const (*this).value,
        );
        if !s.is_null() {
            optional::<string_view>::assign_v_string_view(&raw mut out, s);
        }
        out
    }

    #[inline]
    pub unsafe fn get_scalar_u8(this: *const Self) -> optional<u8> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<u8>::from_v(*i as u8) } else { optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u32(this: *const Self) -> optional<u32> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<u32>::from_v(*i as u32) } else { optional::<u32>::from_nullopt_t_u32(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_usize(this: *const Self) -> optional<usize> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<usize>::from_v(*i) } else { optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u16(this: *const Self) -> optional<u16> {
        let i = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, usize, 1>(
            &raw const (*this).value,
        );
        if !i.is_null() { optional::<u16>::from_v(*i as u16) } else { optional::<u16>::from_nullopt_t_u16(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_flag(this: *const Self) -> optional<i32> {
        let mut inner = Self::get_scalar_i32(this);
        if inner.to_bool() {
            optional::<i32>::from_v(*optional::<i32>::deref_mut(&raw mut inner))
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn mutable_scalar_usize(this: *mut Self) -> *mut usize {
        if !holds_alternative::<*const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, 1>(
            &raw const (*this).value,
        ) {
            variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::emplace_usize(
                &raw mut (*this).value,
            );
        }
        get_mut_monostate::<TraitsF64, UnionMonostateAvailable, usize, ()>(&raw mut (*this).value)
    }

    /// If this node contains subs, return it as a Span. Otherwise, nullopt.
    #[inline]
    pub unsafe fn subs(this: *const Self) -> optional<Span<Self>> {
        let i = get_if_2::<
            variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
            vector<Self, allocator<Self>>,
            4,
        >(&raw const (*this).value);
        if !i.is_null() {
            return optional::<Span<Self>>::from_v_ir_object(i);
        }
        // The empty vector is serialized the same way as the monostate: nothing.
        // Handle that case too.
        if holds_alternative::<*const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, 0>(
            &raw const (*this).value,
        ) {
            return optional::from_v(<Span<Self>>::new());
        }
        optional::from_nullopt_t(NULLOPT)
    }

    /// Set this node to contain subs, and return a reference to the vector of
    /// them.
    /// Overwrites any existing data.
    #[inline]
    pub unsafe fn mutable_subs(this: *mut Self) -> *mut vector<Self, allocator<Self>> {
        if !holds_alternative::<*const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, 4>(
            &raw const (*this).value,
        ) {
            variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::emplace_ir_object(
                &raw mut (*this).value,
            );
        }
        get_mut_2::<
            variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
            vector<Self, allocator<Self>>,
            4,
            *mut ImplUsize,
            (),
        >(&raw mut (*this).value)
    }

    #[inline]
    pub unsafe fn from_corpus_string(ret: *mut Self, value: *const string) {
        Self::construct(
            ret,
            &mut rt::scoped(
                variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg_string::<
                    *const string,
                    *const string,
                >(value),
            )
            .0,
        );
    }

    #[inline]
    pub unsafe fn from_corpus_u8(ret: *mut Self, value: *const vector<u8, allocator<u8>>) {
        Self::construct(
            ret,
            &mut rt::scoped(
                variant::<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>::from_arg_string::<
                    *mut string,
                    string,
                >(
                    &mut rt::scoped(string::with_s_and_n(
                        vector::<u8, allocator<u8>>::data(value) as *const i8,
                        vector::<u8, allocator<u8>>::size(value),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
            )
            .0,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FromCorpusClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl FromCorpusClosure<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const i32,
        elem_4: *const i32,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 4);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
            IRObject::from_corpus::<i32>(t_3.p(), *elem_3);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_3.live());
            IRObject::from_corpus::<i32>(t_4.p(), *elem_4);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_4.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const u8,
        elem_2: *const u8,
        elem_3: *const u8,
        elem_4: *const u8,
        elem_5: *const u8,
        elem_6: *const u8,
        elem_7: *const u8,
        elem_8: *const u8,
        elem_9: *const u8,
        elem_10: *const u8,
        elem_11: *const u8,
        elem_12: *const u8,
        elem_13: *const u8,
        elem_14: *const u8,
        elem_15: *const u8,
        elem_16: *const u8,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 16);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            rt::temp!(t_5, IRObject);
            rt::temp!(t_6, IRObject);
            rt::temp!(t_7, IRObject);
            rt::temp!(t_8, IRObject);
            rt::temp!(t_9, IRObject);
            rt::temp!(t_10, IRObject);
            rt::temp!(t_11, IRObject);
            rt::temp!(t_12, IRObject);
            rt::temp!(t_13, IRObject);
            rt::temp!(t_14, IRObject);
            rt::temp!(t_15, IRObject);
            rt::temp!(t_16, IRObject);
            IRObject::from_corpus::<u8>(t.p(), *elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus::<u8>(t_2.p(), *elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
            IRObject::from_corpus::<u8>(t_3.p(), *elem_3);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_3.live());
            IRObject::from_corpus::<u8>(t_4.p(), *elem_4);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_4.live());
            IRObject::from_corpus::<u8>(t_5.p(), *elem_5);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_5.live());
            IRObject::from_corpus::<u8>(t_6.p(), *elem_6);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_6.live());
            IRObject::from_corpus::<u8>(t_7.p(), *elem_7);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_7.live());
            IRObject::from_corpus::<u8>(t_8.p(), *elem_8);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_8.live());
            IRObject::from_corpus::<u8>(t_9.p(), *elem_9);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_9.live());
            IRObject::from_corpus::<u8>(t_10.p(), *elem_10);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_10.live());
            IRObject::from_corpus::<u8>(t_11.p(), *elem_11);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_11.live());
            IRObject::from_corpus::<u8>(t_12.p(), *elem_12);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_12.live());
            IRObject::from_corpus::<u8>(t_13.p(), *elem_13);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_13.live());
            IRObject::from_corpus::<u8>(t_14.p(), *elem_14);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_14.live());
            IRObject::from_corpus::<u8>(t_15.p(), *elem_15);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_15.live());
            IRObject::from_corpus::<u8>(t_16.p(), *elem_16);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_16.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const vector<u8, allocator<u8>>,
        elem_4: *const bool,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 4);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
            IRObject::from_corpus_u8(t_3.p(), elem_3);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_3.live());
            IRObject::from_corpus::<bool>(t_4.p(), *elem_4);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_4.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const vector<u8, allocator<u8>>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 3);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
            IRObject::from_corpus_u8(t_3.p(), elem_3);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_3.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<tuple_1_3> {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const i32) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 1);
        {
            rt::temp!(t, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const string, elem_2: *const string) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 2);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::from_corpus_string(t.p(), elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus_string(t_2.p(), elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const string) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 1);
        {
            rt::temp!(t, IRObject);
            IRObject::from_corpus_string(t.p(), elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl FromCorpusClosure<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const vector<i32, allocator<i32>>,
        elem_2: *const i32,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        vector::<IRObject, allocator<IRObject>>::reserve_3(v, 2);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::from_corpus_vector::<i32>(t.p(), elem);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            vector::<IRObject, allocator<IRObject>>::push_back_move_2(v, t_2.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObject {
    #[inline]
    pub unsafe fn to_corpus_bool(this: *const Self) -> optional<bool> {
        let mut v = Self::get_scalar_bool(this);
        if v.to_bool() {
            return optional::from_v(*optional::<bool>::deref_mut(&raw mut v));
        }
        optional::<bool>::from_nullopt_t_bool(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_i8(this: *const Self) -> optional<i8> {
        let mut v = Self::get_scalar_i8(this);
        if v.to_bool() {
            return optional::from_v(*optional::<i8>::deref_mut(&raw mut v));
        }
        optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_f64(this: *const Self) -> optional<f64> {
        let mut v = Self::get_scalar_f64(this);
        if v.to_bool() {
            return optional::from_v(*optional::<f64>::deref_mut(&raw mut v));
        }
        optional::<f64>::from_nullopt_t_f64(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_element_of_impl_corpus_type(this: *const Self) -> optional<usize> {
        let mut v = Self::get_scalar_element_of_impl_corpus_type(this);
        if v.to_bool() {
            return optional::from_v(*optional::<usize>::deref_mut(&raw mut v));
        }
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_i32(this: *const Self) -> optional<i32> {
        let mut v = Self::get_scalar_i32(this);
        if v.to_bool() {
            return optional::from_v(*optional::<i32>::deref_mut(&raw mut v));
        }
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_i32_array(this: *const Self) -> optional<array<i32, 4>> {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != 4
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts = apply_index_4_3::<IRObjectToCorpusClosure_2<array<i32, 4>>, TupleI32OptionalI32Optional>(
            IRObjectToCorpusClosure_2::<array<i32, 4>> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        apply_4::<
            *mut IRObjectToCorpusClosure<array<i32, 4>>,
            *mut TupleI32OptionalI32Optional,
            optional<array<i32, 4>>,
            IRObjectToCorpusClosure<array<i32, 4>>,
            *mut TupleI32OptionalI32Optional,
            (),
            (),
            (),
            (),
            (),
            0,
            0,
        >(
            &mut IRObjectToCorpusClosure::<array<i32, 4>> { _empty: 0, _of: std::marker::PhantomData }, &raw mut parts
        )
    }

    #[inline]
    pub unsafe fn to_corpus_u8_array(this: *const Self) -> optional<array<u8, 16>> {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != 16
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts = apply_index_16_3::<IRObjectToCorpusClosure_2<array<u8, 16>>, tuple_16<optional<u8>>>(
            IRObjectToCorpusClosure_2::<array<u8, 16>> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        apply_move_ref::<IRObjectToCorpusClosure<array<u8, 16>>, optional<u8>, optional<array<u8, 16>>>(
            &mut IRObjectToCorpusClosure::<array<u8, 16>> { _empty: 0, _of: std::marker::PhantomData },
            &raw mut parts,
        )
    }

    #[inline]
    pub unsafe fn to_corpus_string(ret: *mut OptionalStringBasicString, this: *const Self) {
        let mut v = Self::get_scalar_string(this);
        if optional::<string_view>::to_bool_2(&raw const v) {
            *ret = {
                OptionalStringBasicString::from_v(
                    &mut rt::scoped(string::with_t(
                        *optional::<string_view>::deref_mut_2(&raw mut v),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                )
            };
            return;
        }
        *ret = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn to_corpus_i32_tuple(this: *const Self) -> OptionalI32Tuple {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != 1
        {
            return OptionalI32Tuple::from_nullopt_t(NULLOPT);
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts = apply_index_1::<IRObjectToCorpusClosure_2<tuple_1_3>, TupleOptional_2<optional<i32>>, (), ()>(
            IRObjectToCorpusClosure_2::<tuple_1_3> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        apply_move_3::<
            IRObjectToCorpusClosure<tuple_1_3>,
            *mut TupleOptional_2<optional<i32>>,
            OptionalI32Tuple,
            *mut optional<i32>,
            optional<i32>,
            (),
        >(&mut IRObjectToCorpusClosure::<tuple_1_3> { _empty: 0, _of: std::marker::PhantomData }, &raw mut parts)
    }

    #[inline]
    pub unsafe fn to_corpus_u8_vector(ret: *mut OptionalU8Vector, this: *const Self) {
        let v = get_if_2::<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>, string, 3>(
            &raw const (*this).value,
        );
        if !v.is_null() {
            rt::scoped!(vector<u8, allocator<u8>>, out = vector::<u8, allocator<u8>>::new());
            vector::<u8, allocator<u8>>::resize_usize(&raw mut out, string::size(v));
            if !string::empty(v) {
                rt::memcpy(
                    vector::<u8, allocator<u8>>::data_mut(&raw mut out) as *mut rt::c_void,
                    string::data(v) as *const rt::c_void,
                    string::size(v),
                );
            }
            *ret = OptionalU8Vector::from_v(&raw mut out);
            return;
        }
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems) {
            *ret = OptionalU8Vector::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, out = vector::<u8, allocator<u8>>::new());
        let range = optional::<Span<Self>>::deref_mut_2(&raw mut elems);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut inner = Self::to_corpus_u8(elem);
            if inner.to_bool() {
                vector::<u8, allocator<u8>>::insert_2(
                    &raw mut out,
                    __wrap_iter::<*const u8>::from_ptr(vector::<u8, allocator<u8>>::end_mut(&raw mut out)),
                    optional::<u8>::deref_move(&raw mut inner),
                );
            } else {
                *ret = OptionalU8Vector::from_nullopt_t(NULLOPT);
                return;
            }
        }
        *ret = OptionalU8Vector::from_v(&raw mut out);
    }

    #[inline]
    pub unsafe fn to_corpus_u8(this: *const Self) -> optional<u8> {
        let mut v = Self::get_scalar_u8(this);
        if v.to_bool() {
            return optional::from_v(*optional::<u8>::deref_mut(&raw mut v));
        }
        optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_u32(this: *const Self) -> optional<u32> {
        let mut v = Self::get_scalar_u32(this);
        if v.to_bool() {
            return optional::from_v(*optional::<u32>::deref_mut(&raw mut v));
        }
        optional::<u32>::from_nullopt_t_u32(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_usize(this: *const Self) -> optional<usize> {
        let mut v = Self::get_scalar_usize(this);
        if v.to_bool() {
            return optional::from_v(*optional::<usize>::deref_mut(&raw mut v));
        }
        optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_u16(this: *const Self) -> optional<u16> {
        let mut v = Self::get_scalar_u16(this);
        if v.to_bool() {
            return optional::from_v(*optional::<u16>::deref_mut(&raw mut v));
        }
        optional::<u16>::from_nullopt_t_u16(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_flag(this: *const Self) -> optional<i32> {
        let mut v = Self::get_scalar_flag(this);
        if v.to_bool() {
            return optional::from_v(*optional::<i32>::deref_mut(&raw mut v));
        }
        optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectToCorpusClosure_2<T> {
    pub it: *mut *const IRObject,
    pub _of: std::marker::PhantomData<T>,
}

impl IRObjectToCorpusClosure_2<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
        i_5: integral_constant<usize>,
        i_6: integral_constant<usize>,
        i_7: integral_constant<usize>,
        i_8: integral_constant<usize>,
        i_9: integral_constant<usize>,
        i_10: integral_constant<usize>,
        i_11: integral_constant<usize>,
        i_12: integral_constant<usize>,
        i_13: integral_constant<usize>,
        i_14: integral_constant<usize>,
        i_15: integral_constant<usize>,
        i_16: integral_constant<usize>,
    ) -> tuple_16<optional<u8>> {
        let v = *(*this).it;
        *(*this).it = v.add(1);
        tuple_16::<optional<u8>>::with_16_u(
            IRObject::to_corpus_u8(v),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_u8({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
        )
    }
}

impl IRObjectToCorpusClosure_2<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32OptionalBool,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalU8Vector);
            let v = *(*this).it;
            *(*this).it = v.add(1);
            TupleI32OptionalBool::construct::<optional<i32>, optional<i32>>(
                ret,
                IRObject::to_corpus_i32(v),
                IRObject::to_corpus_i32({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
                {
                    IRObject::to_corpus_u8_vector(t.p(), {
                        let v_2 = *(*this).it;
                        *(*this).it = v_2.add(1);
                        v_2
                    });
                    t.live()
                },
                &mut IRObject::to_corpus_bool({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
            );
        }
    }
}

impl IRObjectToCorpusClosure_2<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleI32OptionalI32Optional {
        let v = *(*this).it;
        *(*this).it = v.add(1);
        TupleI32OptionalI32Optional::with_4_u(
            IRObject::to_corpus_i32(v),
            IRObject::to_corpus_i32({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_i32({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus_i32({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
        )
    }
}

impl IRObjectToCorpusClosure_2<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32OptionalI32,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalU8Vector);
            let v = *(*this).it;
            *(*this).it = v.add(1);
            TupleI32OptionalI32::construct_with_3_u::<optional<i32>, optional<i32>, optional<i32>>(
                ret,
                IRObject::to_corpus_i32(v),
                IRObject::to_corpus_i32({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
                {
                    IRObject::to_corpus_u8_vector(t.p(), {
                        let v_2 = *(*this).it;
                        *(*this).it = v_2.add(1);
                        v_2
                    });
                    t.live()
                },
            );
        }
    }
}

impl IRObjectToCorpusClosure_2<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleOptionalOptional_2<OptionalI32Vector, optional<i32>>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalI32Vector);
            IRObject::to_corpus_vector::<i32>(t.p(), {
                let v = *(*this).it;
                *(*this).it = v.add(1);
                v
            });
            TupleOptionalOptional_2::<OptionalI32Vector, optional<i32>>::construct(
                ret,
                t.live(),
                &mut IRObject::to_corpus_i32({
                    let v = *(*this).it;
                    *(*this).it = v.add(1);
                    v
                }),
            );
        }
    }
}

impl IRObjectToCorpusClosure_2<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, OptionalStringBasicString);
            IRObject::to_corpus_string(t.p(), {
                let v = *(*this).it;
                *(*this).it = v.add(1);
                v
            });
            TupleOptionalOptional::<OptionalStringBasicString, OptionalStringBasicString>::construct(ret, t.live(), {
                IRObject::to_corpus_string(t_2.p(), {
                    let v = *(*this).it;
                    *(*this).it = v.add(1);
                    v
                });
                t_2.live()
            });
        }
    }
}

impl IRObjectToCorpusClosure_2<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleOptional<OptionalStringBasicString>,
        this: *const Self,
        i: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, OptionalStringBasicString);
            IRObject::to_corpus_string(t.p(), {
                let v = *(*this).it;
                *(*this).it = v.add(1);
                v
            });
            TupleOptional::<OptionalStringBasicString>::construct(ret, t.live());
        }
    }
}

impl IRObjectToCorpusClosure_2<tuple_1_3> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> TupleOptional_2<optional<i32>> {
        let v = *(*this).it;
        *(*this).it = v.add(1);
        TupleOptional_2::from_optional(IRObject::to_corpus_i32(v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectToCorpusClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl IRObjectToCorpusClosure<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional<i32>,
        part_4: *mut optional<i32>,
    ) -> optional<array<i32, 4>> {
        if !(*part).to_bool() || (!(*part_2).to_bool() || (!(*part_3).to_bool() || !(*part_4).to_bool())) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(array::<i32, 4> {
            __elems: [
                *optional::<i32>::deref_move(part),
                *optional::<i32>::deref_move(part_2),
                *optional::<i32>::deref_move(part_3),
                *optional::<i32>::deref_move(part_4),
            ],
        })
    }
}

impl IRObjectToCorpusClosure<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalI32TupleBool,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut OptionalU8Vector,
        part_4: *mut optional<bool>,
    ) {
        if !(*part).to_bool() || (!(*part_2).to_bool() || (!OptionalU8Vector::to_bool(part_3) || !(*part_4).to_bool()))
        {
            *ret = OptionalI32TupleBool::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalI32TupleBool::from_v(
                &mut rt::scoped(TupleI32I32U8Allocator::with_4_u_i32(
                    *optional::<i32>::deref_move(part),
                    *optional::<i32>::deref_move(part_2),
                    OptionalU8Vector::deref_move(part_3),
                    optional::<bool>::deref_move(part_4),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalI32TupleU8,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut OptionalU8Vector,
    ) {
        if !(*part).to_bool() || (!(*part_2).to_bool() || !OptionalU8Vector::to_bool(part_3)) {
            *ret = OptionalI32TupleU8::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalI32TupleU8::from_v(
                &mut rt::scoped(TupleI32I32U8::with_3_u_i32(
                    *optional::<i32>::deref_move(part),
                    *optional::<i32>::deref_move(part_2),
                    OptionalU8Vector::deref_move(part_3),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<tuple_1_3> {
    #[inline]
    pub unsafe fn call(this: *const Self, part: *mut optional<i32>) -> OptionalI32Tuple {
        if !(*part).to_bool() {
            return OptionalI32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalI32Tuple::from_v(tuple_1_3::new_2(*optional::<i32>::deref_move(part)))
    }
}

impl IRObjectToCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalStringTupleString,
        this: *const Self,
        part: *mut OptionalStringBasicString,
        part_2: *mut OptionalStringBasicString,
    ) {
        if !OptionalStringBasicString::to_bool(part) || !OptionalStringBasicString::to_bool(part_2) {
            *ret = OptionalStringTupleString::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalStringTupleString::from_v(
                &mut rt::scoped(TupleStringBasicStringString::new(
                    OptionalStringBasicString::deref_move(part),
                    OptionalStringBasicString::deref_move(part_2),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(ret: *mut OptionalStringTupleI8, this: *const Self, part: *mut OptionalStringBasicString) {
        if !OptionalStringBasicString::to_bool(part) {
            *ret = OptionalStringTupleI8::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalStringTupleI8::from_v(
                &mut rt::scoped(TupleStringBasicStringI8::new(OptionalStringBasicString::deref_move(part))).0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalI32VectorTuple,
        this: *const Self,
        part: *mut OptionalI32Vector,
        part_2: *mut optional<i32>,
    ) {
        if !OptionalI32Vector::to_bool(part) || !(*part_2).to_bool() {
            *ret = OptionalI32VectorTuple::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalI32VectorTuple::from_v(
                &mut rt::scoped(TupleI32VectorI32::new(
                    OptionalI32Vector::deref_move(part),
                    optional::<i32>::deref_move(part_2),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        part: *mut optional<u8>,
        part_2: *mut optional<u8>,
        part_3: *mut optional<u8>,
        part_4: *mut optional<u8>,
        part_5: *mut optional<u8>,
        part_6: *mut optional<u8>,
        part_7: *mut optional<u8>,
        part_8: *mut optional<u8>,
        part_9: *mut optional<u8>,
        part_10: *mut optional<u8>,
        part_11: *mut optional<u8>,
        part_12: *mut optional<u8>,
        part_13: *mut optional<u8>,
        part_14: *mut optional<u8>,
        part_15: *mut optional<u8>,
        part_16: *mut optional<u8>,
    ) -> optional<array<u8, 16>> {
        if !(*part).to_bool()
            || (!(*part_2).to_bool()
                || (!(*part_3).to_bool()
                    || (!(*part_4).to_bool()
                        || (!(*part_5).to_bool()
                            || (!(*part_6).to_bool()
                                || (!(*part_7).to_bool()
                                    || (!(*part_8).to_bool()
                                        || (!(*part_9).to_bool()
                                            || (!(*part_10).to_bool()
                                                || (!(*part_11).to_bool()
                                                    || (!(*part_12).to_bool()
                                                        || (!(*part_13).to_bool()
                                                            || (!(*part_14).to_bool()
                                                                || (!(*part_15).to_bool()
                                                                    || !(*part_16).to_bool()))))))))))))))
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(array::<u8, 16> {
            __elems: [
                *optional::<u8>::deref_move(part),
                *optional::<u8>::deref_move(part_2),
                *optional::<u8>::deref_move(part_3),
                *optional::<u8>::deref_move(part_4),
                *optional::<u8>::deref_move(part_5),
                *optional::<u8>::deref_move(part_6),
                *optional::<u8>::deref_move(part_7),
                *optional::<u8>::deref_move(part_8),
                *optional::<u8>::deref_move(part_9),
                *optional::<u8>::deref_move(part_10),
                *optional::<u8>::deref_move(part_11),
                *optional::<u8>::deref_move(part_12),
                *optional::<u8>::deref_move(part_13),
                *optional::<u8>::deref_move(part_14),
                *optional::<u8>::deref_move(part_15),
                *optional::<u8>::deref_move(part_16),
            ],
        })
    }
}

impl rt::Destroy for IRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut IRObject) { IRObject::destroy(this) }
}

rt::forward!(IRObject as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(IRObject as New<bool>: new(v: bool) -> Self = Self::with_v_bool);
rt::forward!(IRObject as New<i8>: new(v: i8) -> Self = Self::with_v_i8);

impl New<usize> for IRObject {
    #[inline(always)]
    unsafe fn new(v: usize) -> Self { IRObject::with_v(v) }
}

impl New<i32> for IRObject {
    #[inline(always)]
    unsafe fn new(v: i32) -> Self { IRObject::with_v_2(v) }
}

rt::forward!(IRObject as New<u8>: new(v: u8) -> Self = Self::with_v_u8);
rt::forward!(IRObject as New<u32>: new(v: u32) -> Self = Self::with_v_u32);
rt::forward!(IRObject as New<u16>: new(v: u16) -> Self = Self::with_v_u16);
rt::forward!(IRObject as New<f64>: new(v: f64) -> Self = Self::with_v_f64);

pub trait Emplace<_Tp, const IP: usize>: Sized {
    unsafe fn emplace(
        this: *mut variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    ) -> *mut _Tp;
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> IRObject;
}

rt::forward!(IRObject as FromCorpus<string>: from_corpus(ret: *mut Self, value: *const string) = Self::from_corpus_string);

impl<T: Copy> FromCorpus<vector<T, allocator<T>>> for IRObject
where
    Self: New<T>,
{
    #[inline(always)]
    unsafe fn from_corpus(ret: *mut Self, value: *const vector<T, allocator<T>>) {
        IRObject::from_corpus_vector::<T>(ret, value)
    }
}

rt::forward!(FromCorpusClosure<array<i32, 4>> as CallWith4Inner<IRObject, *const i32, *const i32, *const i32, *const i32, i32, i32, i32, i32>: call(ret: *mut IRObject, this: *const Self, elem: *const i32, elem_2: *const i32, elem_3: *const i32, elem_4: *const i32) = FromCorpusClosure::<array<i32, 4>>::call);
rt::forward!(FromCorpusClosure<TupleI32I32U8Allocator> as CallWith4Inner<IRObject, *const i32, *const i32, *const vector<u8, allocator<u8>>, *const bool, i32, i32, vector<u8, allocator<u8>>, bool>: call(ret: *mut IRObject, this: *const Self, elem: *const i32, elem_2: *const i32, elem_3: *const vector<u8, allocator<u8>>, elem_4: *const bool) = FromCorpusClosure::<TupleI32I32U8Allocator>::call);
rt::forward!(FromCorpusClosure<TupleI32I32U8> as CallWith3Inner<IRObject, *const i32, *const i32, *const vector<u8, allocator<u8>>, i32, i32, vector<u8, allocator<u8>>>: call(ret: *mut IRObject, this: *const Self, elem: *const i32, elem_2: *const i32, elem_3: *const vector<u8, allocator<u8>>) = FromCorpusClosure::<TupleI32I32U8>::call);
rt::forward!(FromCorpusClosure<tuple_1_3> as CallWithAs<IRObject, *const i32, i32>: call(ret: *mut IRObject, this: *const Self, elem: *const i32) = FromCorpusClosure::<tuple_1_3>::call);
rt::forward!(FromCorpusClosure<TupleStringBasicStringString> as CallWith2Ops<IRObject, *const string, *const string, string, string>: call(ret: *mut IRObject, this: *const Self, elem: *const string, elem_2: *const string) = FromCorpusClosure::<TupleStringBasicStringString>::call);
rt::forward!(FromCorpusClosure<TupleStringBasicStringI8> as CallWithAs<IRObject, *const string, string>: call(ret: *mut IRObject, this: *const Self, elem: *const string) = FromCorpusClosure::<TupleStringBasicStringI8>::call);
rt::forward!(FromCorpusClosure<TupleI32VectorI32> as CallWith2Ops<IRObject, *const vector<i32, allocator<i32>>, *const i32, vector<i32, allocator<i32>>, i32>: call(ret: *mut IRObject, this: *const Self, elem: *const vector<i32, allocator<i32>>, elem_2: *const i32) = FromCorpusClosure::<TupleI32VectorI32>::call);
rt::forward!(IRObject as ToCorpus<bool>: to_corpus(this: *const Self) -> optional<bool> = Self::to_corpus_bool);
rt::forward!(IRObject as ToCorpus<i8>: to_corpus(this: *const Self) -> optional<i8> = Self::to_corpus_i8);
rt::forward!(IRObject as ToCorpus<f64>: to_corpus(this: *const Self) -> optional<f64> = Self::to_corpus_f64);
rt::forward!(IRObject as ToCorpus<i32>: to_corpus(this: *const Self) -> optional<i32> = Self::to_corpus_i32);
rt::forward!(IRObject as container_of_impl::ToCorpus<string>: to_corpus(ret: *mut OptionalStringBasicString, this: *const Self) = Self::to_corpus_string);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<i32, allocator<i32>>>: to_corpus(ret: *mut OptionalI32Vector, this: *const Self) = Self::to_corpus_vector::<i32>);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<u16, allocator<u16>>>: to_corpus(ret: *mut OptionalU16, this: *const Self) = Self::to_corpus_vector::<u16>);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<u8, allocator<u8>>>: to_corpus(ret: *mut OptionalU8Vector, this: *const Self) = Self::to_corpus_u8_vector);
rt::forward!(IRObject as ToCorpus<u8>: to_corpus(this: *const Self) -> optional<u8> = Self::to_corpus_u8);
rt::forward!(IRObject as ToCorpus<u32>: to_corpus(this: *const Self) -> optional<u32> = Self::to_corpus_u32);
rt::forward!(IRObject as ToCorpus<u16>: to_corpus(this: *const Self) -> optional<u16> = Self::to_corpus_u16);
rt::forward!(IRObjectToCorpusClosure_2<array<u8, 16>> as CallWith15I_2<tuple_16<optional<u8>>>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>, i_5: integral_constant<usize>, i_6: integral_constant<usize>, i_7: integral_constant<usize>, i_8: integral_constant<usize>, i_9: integral_constant<usize>, i_10: integral_constant<usize>, i_11: integral_constant<usize>, i_12: integral_constant<usize>, i_13: integral_constant<usize>, i_14: integral_constant<usize>, i_15: integral_constant<usize>, i_16: integral_constant<usize>) -> tuple_16<optional<u8>> = IRObjectToCorpusClosure_2::<array<u8, 16>>::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleI32I32U8Allocator> as CallWith3I_3<TupleI32OptionalBool>: call(ret: *mut TupleI32OptionalBool, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) = IRObjectToCorpusClosure_2::<TupleI32I32U8Allocator>::call);
rt::forward!(IRObjectToCorpusClosure_2<array<i32, 4>> as CallWith3I<TupleI32OptionalI32Optional>: call(this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>, i_4: integral_constant<usize>) -> TupleI32OptionalI32Optional = IRObjectToCorpusClosure_2::<array<i32, 4>>::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleI32I32U8> as CallWithIsAndIs<TupleI32OptionalI32>: call(ret: *mut TupleI32OptionalI32, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>, i_3: integral_constant<usize>) = IRObjectToCorpusClosure_2::<TupleI32I32U8>::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleI32VectorI32> as CallWithIs<TupleOptionalOptional_2<OptionalI32Vector, optional<i32>>, (), (), (), (), (), ()>: call(ret: *mut TupleOptionalOptional_2<OptionalI32Vector, optional<i32>>, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = IRObjectToCorpusClosure_2::<TupleI32VectorI32>::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleStringBasicStringString> as CallWithIs<TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>, (), (), (), (), (), ()>: call(ret: *mut TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>, this: *const Self, i: integral_constant<usize>, i_2: integral_constant<usize>) = IRObjectToCorpusClosure_2::<TupleStringBasicStringString>::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleStringBasicStringI8> as Call_2<TupleOptional<OptionalStringBasicString>, (), (), ()>: call(ret: *mut TupleOptional<OptionalStringBasicString>, this: *const Self, i: integral_constant<usize>) = IRObjectToCorpusClosure_2::<TupleStringBasicStringI8>::call);
rt::forward!(IRObjectToCorpusClosure_2<tuple_1_3> as Call<TupleOptional_2<optional<i32>>, (), ()>: call(this: *const Self, i: integral_constant<usize>) -> TupleOptional_2<optional<i32>> = IRObjectToCorpusClosure_2::<tuple_1_3>::call);
rt::forward!(IRObjectToCorpusClosure<array<i32, 4>> as CallWith4Ops<*mut optional<i32>, *mut optional<i32>, *mut optional<i32>, optional<array<i32, 4>>, optional<i32>, optional<i32>, optional<i32>>: call(this: *const Self, part: *mut optional<i32>, part_2: *mut optional<i32>, part_3: *mut optional<i32>, part_4: *mut optional<i32>) -> optional<array<i32, 4>> = IRObjectToCorpusClosure::<array<i32, 4>>::call);
rt::forward!(IRObjectToCorpusClosure<TupleI32I32U8Allocator> as CallWith4Inner<OptionalI32TupleBool, *mut optional<i32>, *mut optional<i32>, *mut OptionalU8Vector, *mut optional<bool>, optional<i32>, optional<i32>, OptionalU8Vector, optional<bool>>: call(ret: *mut OptionalI32TupleBool, this: *const Self, part: *mut optional<i32>, part_2: *mut optional<i32>, part_3: *mut OptionalU8Vector, part_4: *mut optional<bool>) = IRObjectToCorpusClosure::<TupleI32I32U8Allocator>::call);
rt::forward!(IRObjectToCorpusClosure<TupleI32I32U8> as CallWith3Inner<OptionalI32TupleU8, *mut optional<i32>, *mut optional<i32>, *mut OptionalU8Vector, optional<i32>, optional<i32>, OptionalU8Vector>: call(ret: *mut OptionalI32TupleU8, this: *const Self, part: *mut optional<i32>, part_2: *mut optional<i32>, part_3: *mut OptionalU8Vector) = IRObjectToCorpusClosure::<TupleI32I32U8>::call);
rt::forward!(IRObjectToCorpusClosure<tuple_1_3> as CallWithArgsAndArgs<*mut optional<i32>, OptionalI32Tuple, optional<i32>, (), 0, 0, 0>: call(this: *const Self, part: *mut optional<i32>) -> OptionalI32Tuple = IRObjectToCorpusClosure::<tuple_1_3>::call);
rt::forward!(IRObjectToCorpusClosure<TupleStringBasicStringString> as CallWith2Ops<OptionalStringTupleString, *mut OptionalStringBasicString, *mut OptionalStringBasicString, OptionalStringBasicString, OptionalStringBasicString>: call(ret: *mut OptionalStringTupleString, this: *const Self, part: *mut OptionalStringBasicString, part_2: *mut OptionalStringBasicString) = IRObjectToCorpusClosure::<TupleStringBasicStringString>::call);
rt::forward!(IRObjectToCorpusClosure<TupleStringBasicStringI8> as CallWithAs<OptionalStringTupleI8, *mut OptionalStringBasicString, OptionalStringBasicString>: call(ret: *mut OptionalStringTupleI8, this: *const Self, part: *mut OptionalStringBasicString) = IRObjectToCorpusClosure::<TupleStringBasicStringI8>::call);
rt::forward!(IRObjectToCorpusClosure<TupleI32VectorI32> as CallWith2Ops<OptionalI32VectorTuple, *mut OptionalI32Vector, *mut optional<i32>, OptionalI32Vector, optional<i32>>: call(ret: *mut OptionalI32VectorTuple, this: *const Self, part: *mut OptionalI32Vector, part_2: *mut optional<i32>) = IRObjectToCorpusClosure::<TupleI32VectorI32>::call);
rt::forward!(IRObjectToCorpusClosure<array<u8, 16>> as CallWith16Inner<optional<u8>, optional<array<u8, 16>>>: call(this: *const Self, part: *mut optional<u8>, part_2: *mut optional<u8>, part_3: *mut optional<u8>, part_4: *mut optional<u8>, part_5: *mut optional<u8>, part_6: *mut optional<u8>, part_7: *mut optional<u8>, part_8: *mut optional<u8>, part_9: *mut optional<u8>, part_10: *mut optional<u8>, part_11: *mut optional<u8>, part_12: *mut optional<u8>, part_13: *mut optional<u8>, part_14: *mut optional<u8>, part_15: *mut optional<u8>, part_16: *mut optional<u8>) -> optional<array<u8, 16>> = IRObjectToCorpusClosure::<array<u8, 16>>::call);

pub trait Visit: Sized {
    unsafe fn visit(
        __visitor: Self,
        __vs: *const variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputVisitor {
    pub indent: i32,
    pub out: *mut string,
}

impl OutputVisitor {
    #[inline]
    pub unsafe fn call(this: *const Self, value: usize) {
        {
            rt::local!(t, AlphaNum);
            str_append_with_b((*this).out, &AlphaNum::new(c"i: ".as_ptr()), {
                AlphaNum::construct_from_usize(t, value);
                t
            });
        }
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, value: f64) {
        // Print with the maximum precision necessary to prevent losses.
        str_append_format_f64(
            (*this).out,
            &FormatSpecTemplate2::<655355, 0x9fe00>::new(c"d: %.*g".as_ptr()),
            MAX_DIGITS10_F64_STATIC.p(),
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn call_string(this: *const Self, value: *const string) {
        str_append((*this).out, &AlphaNum::new(c"s: \"".as_ptr()));
        for c in rt::values(string::begin(value).__i, string::end(value).__i) {
            if isprint(c as i32) != 0 && c != 92 && c as u8 != b'"' {
                string::append_usize((*this).out, 1, c);
            } else {
                str_append_format::<0x1fffb, i8>(
                    (*this).out,
                    &FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".as_ptr()),
                    &raw const c,
                );
            }
        }
        str_append((*this).out, &AlphaNum::new(c"\"".as_ptr()));
    }

    #[inline]
    pub unsafe fn call_ir_object(this: *const Self, value: *const vector<IRObject, allocator<IRObject>>) {
        for sub in rt::each(
            vector::<IRObject, allocator<IRObject>>::begin(value).__i,
            vector::<IRObject, allocator<IRObject>>::end(value).__i,
        ) {
            let has_subs = IRObject::has_subs(sub);
            str_append_format_i8(
                (*this).out,
                &FormatSpecTemplate3::<655355, 262148, 262148>::new(c"%*ssub {%s".as_ptr()),
                &raw const (*this).indent,
                rt::EMPTY.as_ptr() as *const [i8; 1],
                if has_subs { rt::literal(b"\n\0") } else { rt::literal(b" \0") },
            );
            IRObject::visit::<Self>(sub, &mut Self { indent: (*this).indent.wrapping_add(2), out: (*this).out });
            str_append_format_str(
                (*this).out,
                &FormatSpecTemplate2::<655355, 262148>::new(c"%*s}\n".as_ptr()),
                &if has_subs { (*this).indent } else { 0 },
                if has_subs { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
            );
        }
    }
}

rt::forward!(OutputVisitor as CallWithArgs<usize, ()>: call(this: *const Self, value: usize) = Self::call);
rt::forward!(OutputVisitor as CallWithArgs<f64, ()>: call(this: *const Self, value: f64) = Self::call_f64);
rt::forward!(OutputVisitor as CallWithArgs<*const string, ()>: call(this: *const Self, value: *const string) = Self::call_string);
rt::forward!(OutputVisitor as CallWithArgs<*const vector<IRObject, allocator<IRObject>>, ()>: call(this: *const Self, value: *const vector<IRObject, allocator<IRObject>>) = Self::call_ir_object);

pub static HEADER: rt::Const<string_view> = rt::Const::new(string_view::of(c"FUZZTESTv1"));

pub unsafe fn read_token(in_: *mut string_view) -> string_view {
    while !(*in_).empty() && isspace(*(*in_).index(0) as i32) != 0 {
        string_view::remove_prefix(in_, 1);
    }
    if (*in_).empty() {
        return *in_;
    }
    let mut end: usize = 1;
    let is_literal = |c: i8| isalnum(c as i32) != 0 || c as u8 == b'+' || c as u8 == b'-' || c as u8 == b'.';
    if is_literal(*(*in_).index(0)) {
        while end < (*in_).size() && is_literal(*(*in_).index(end)) {
            end += 1;
        }
    } else if *(*in_).index(0) as u8 == b'"' {
        while end < (*in_).size() && *(*in_).index(end) as u8 != b'"' {
            end += 1;
        }
        if end < (*in_).size() {
            end += 1;
        }
    }
    let res = (*in_).substr_i8(0, end);
    string_view::remove_prefix(in_, end);
    res
}

pub unsafe fn read_scalar(out: *mut usize, value: string_view) -> bool { simple_atoi::<usize>(value, out) }

pub unsafe fn read_scalar_f64(out: *mut f64, value: string_view) -> bool { simple_atod(value, out) }

pub unsafe fn read_scalar_string(out: *mut string, mut value: string_view) -> bool {
    if value.empty() || *value.index(0) as u8 != b'"' {
        return false;
    }
    string_view::remove_prefix(&raw mut value, 1);
    if value.empty() || *value.back() as u8 != b'"' {
        return false;
    }
    string_view::remove_suffix(&raw mut value, 1);
    while !value.empty() {
        if *value.index(0) != 92 {
            string::add_assign_i8(out, *value.index(0));
            string_view::remove_prefix(&raw mut value, 1);
        } else {
            let mut v: u32 = 0;
            if value.size() < 4 {
                return false;
            }
            for i in 1..4i32 {
                if *value.index(i as usize) < b'0' as i8 || *value.index(i as usize) > b'7' as i8 {
                    return false;
                }
                v = 8u32.wrapping_mul(v).wrapping_add(*value.index(i as usize) as u32).wrapping_sub(b'0' as u32);
            }
            if v > 255 {
                return false;
            }
            string::add_assign_i8(out, v as i8);
            string_view::remove_prefix(&raw mut value, 4);
        }
    }
    true
}

pub const MAX_PARSE_RECURSION_DEPTH: i32 = 128;

pub unsafe fn parse_impl(obj: *mut IRObject, str_: *mut string_view, recursion_depth: i32) -> bool {
    if recursion_depth > MAX_PARSE_RECURSION_DEPTH {
        return false;
    }
    let mut key = read_token(str_);
    if key.empty() || eq(key, string_view::of(c"}")) {
        // The object is empty. Put the token back and return.
        *str_ = string_view::with_s(key.data(), rt::ptr_diff((*str_).data().add((*str_).size()), key.data()) as usize);
        return true;
    }
    if eq(key, string_view::of(c"sub")) {
        let v = IRObject::mutable_subs(obj);
        loop {
            if !eq(read_token(str_), string_view::of(c"{")) {
                return false;
            }
            if !parse_impl(vector::<IRObject, allocator<IRObject>>::emplace_back_4(v), str_, recursion_depth + 1) {
                return false;
            }
            if !eq(read_token(str_), string_view::of(c"}")) {
                return false;
            }
            key = read_token(str_);
            if !eq(key, string_view::of(c"sub")) {
                break;
            }
        }
        // We are done reading this repeated sub.
        // Put the token back for the caller.
        *str_ = string_view::with_s(key.data(), rt::ptr_diff((*str_).data().add((*str_).size()), key.data()) as usize);
        true
    } else {
        if !eq(read_token(str_), string_view::of(c":")) {
            return false;
        }
        let value = read_token(str_);
        if eq(key, string_view::of(c"i")) {
            read_scalar(IRObject::mutable_scalar_usize(obj), value)
        } else if eq(key, string_view::of(c"d")) {
            read_scalar_f64(IRObject::mutable_scalar::<f64, 2, ()>(obj), value)
        } else if eq(key, string_view::of(c"s")) {
            read_scalar_string(IRObject::mutable_scalar::<string, 3, *mut UnionStringBasicString>(obj), value)
        } else {
            // Unrecognized key
            false
        }
    }
}

// NOTE: Binary format assumes the same endianness between producers and
// consumers - we assume little-endianness for now.

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BinaryFormatHeader {
    Empty = 0,
    UInt64,
    Double,
    String,
    Object,
}

impl BinaryFormatHeader {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i8) -> Self {
        if number < Self::Empty as i8 || number > Self::Object as i8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOutputVisitor {
    pub buf: *mut i8,
    pub offset: *mut usize,
}

impl BinaryOutputVisitor {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: monostate) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::Empty as i8;
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, value: usize) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::UInt64 as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(value);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<usize>());
    }

    #[inline]
    pub unsafe fn call_f64(this: *const Self, value: f64) {
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::Double as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut f64).write_unaligned(value);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<f64>());
    }

    #[inline]
    pub unsafe fn call_string(this: *const Self, value: *const string) {
        let size = string::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::String as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
            rt::memcpy(
                (*this).buf.add(*(*this).offset).add(1).add(size_of::<usize>()) as *mut rt::c_void,
                string::data(value) as *const rt::c_void,
                size,
            );
        }
        *(*this).offset = (*(*this).offset).wrapping_add((1 + size_of::<usize>()).wrapping_add(size));
    }

    #[inline]
    pub unsafe fn call_ir_object(this: *const Self, value: *const vector<IRObject, allocator<IRObject>>) {
        let size = vector::<IRObject, allocator<IRObject>>::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::Object as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<usize>());
        for sub in rt::each(
            vector::<IRObject, allocator<IRObject>>::begin(value).__i,
            vector::<IRObject, allocator<IRObject>>::end(value).__i,
        ) {
            IRObject::visit::<Self>(sub, &mut Self { buf: (*this).buf, offset: (*this).offset });
        }
    }
}

rt::forward!(BinaryOutputVisitor as CallWithArgs<monostate, ()>: call(this: *const Self, p1: monostate) = Self::call);
rt::forward!(BinaryOutputVisitor as CallWithArgs<usize, ()>: call(this: *const Self, value: usize) = Self::call_usize);
rt::forward!(BinaryOutputVisitor as CallWithArgs<f64, ()>: call(this: *const Self, value: f64) = Self::call_f64);
rt::forward!(BinaryOutputVisitor as CallWithArgs<*const string, ()>: call(this: *const Self, value: *const string) = Self::call_string);
rt::forward!(BinaryOutputVisitor as CallWithArgs<*const vector<IRObject, allocator<IRObject>>, ()>: call(this: *const Self, value: *const vector<IRObject, allocator<IRObject>>) = Self::call_ir_object);

pub static BINARY_HEADER: rt::Const<string_view> = rt::Const::new(string_view::of(c"FUZZTESTv1b"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryParseBuf {
    pub str_: *const i8,
    pub size: usize,
}

impl BinaryParseBuf {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn advance(this: *mut Self, mut s: usize) {
        if s > (*this).size {
            s = (*this).size;
        }
        (*this).str_ = (*this).str_.add(s);
        (*this).size = (*this).size.wrapping_sub(s);
    }
}

pub unsafe fn binary_parse(obj: *mut IRObject, buf: *mut BinaryParseBuf, recursion_depth: i32) -> bool {
    if recursion_depth > MAX_PARSE_RECURSION_DEPTH {
        return false;
    }
    if (*buf).empty() {
        return false;
    }
    let h = BinaryFormatHeader::from_raw(*(*buf).str_.add(0));
    BinaryParseBuf::advance(buf, 1);
    match h {
        BinaryFormatHeader::Empty => true,
        BinaryFormatHeader::UInt64 => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let t = IRObject::mutable_scalar_usize(obj);
            *t = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::advance(buf, size_of::<usize>());
            true
        }
        BinaryFormatHeader::Double => {
            if (*buf).size < size_of::<f64>() {
                return false;
            }
            let t = IRObject::mutable_scalar::<f64, 2, ()>(obj);
            *t = ((*buf).str_ as *const f64).read_unaligned();
            BinaryParseBuf::advance(buf, size_of::<f64>());
            true
        }
        BinaryFormatHeader::String => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let str_size: usize = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::advance(buf, size_of::<usize>());
            if (*buf).size < str_size {
                return false;
            }
            {
                rt::temp!(t, string);
                *t.p() = string::with_s_and_n((*buf).str_, str_size, rt::zeroed!(allocator<i8>));
                let a = t.live();
                string::assign_move(IRObject::mutable_scalar::<string, 3, *mut UnionStringBasicString>(obj), a);
            }
            BinaryParseBuf::advance(buf, str_size);
            true
        }
        BinaryFormatHeader::Object => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let vec_size: usize = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::advance(buf, size_of::<usize>());
            // This could happen for malformed inputs.
            if vec_size > (*buf).size {
                return false;
            }
            let v = IRObject::mutable_subs(obj);
            vector::<IRObject, allocator<IRObject>>::reserve_3(v, vec_size);
            let mut i: usize = 0;
            while i < vec_size {
                if !binary_parse(vector::<IRObject, allocator<IRObject>>::emplace_back_4(v), buf, recursion_depth + 1) {
                    return false;
                }
                i += 1;
            }
            true
        }
    }
}

pub unsafe fn is_in_binary_format(str_: string_view) -> bool {
    // Not using absl::string_view or std::memcmp because they could be
    // instrumented and using them could pollute coverage.
    str_.size() >= 11
        && rt::memcmp(str_.data() as *const rt::c_void, (*BINARY_HEADER.p()).data() as *const rt::c_void, 11usize) == 0
}

/// Serializes `obj` as a string. This is used to persist the object on
/// files for reproducing bugs later.
pub unsafe fn serialize_ir_object(ret: *mut string, obj: *const IRObject, binary_format: bool) {
    if binary_format {
        let mut offset: usize = 11;
        // Determine the output size before writing to the output to avoid
        // reallocation.
        // buf=
        IRObject::visit::<BinaryOutputVisitor>(
            obj,
            &mut BinaryOutputVisitor { buf: std::ptr::null_mut::<i8>(), offset: &raw mut offset },
        );
        *ret = string::new();
        let _out = rt::guard(ret);
        string::resize(ret, offset);
        rt::memcpy_inline(
            string::data_mut(ret) as *mut rt::c_void,
            (*BINARY_HEADER.p()).data() as *const rt::c_void,
            11usize,
        );
        offset = 11;
        IRObject::visit::<BinaryOutputVisitor>(
            obj,
            &mut BinaryOutputVisitor { buf: string::data_mut(ret), offset: &raw mut offset },
        );
        core::mem::forget(_out);
        return;
    }
    str_cat(ret, &AlphaNum::from_string_view(*HEADER.p()), &AlphaNum::new(c"\n".as_ptr()));
    let _out = rt::guard(ret);
    IRObject::visit::<OutputVisitor>(obj, &mut OutputVisitor { indent: 0, out: ret });
    core::mem::forget(_out);
}

/// Parses `str` and returns an IRObject, or std::nullopt if the parsing failed.
/// TODO(lszekeres): Return StatusOr<IRObject>.
pub unsafe fn parse_ir_object(ret: *mut OptionalIRObject, mut str_: string_view) {
    rt::scoped!(IRObject, object = IRObject::new());
    if is_in_binary_format(str_) {
        let mut buf = BinaryParseBuf { str_: str_.data(), size: str_.size() };
        BinaryParseBuf::advance(&raw mut buf, 11);
        if !binary_parse(&raw mut object, &raw mut buf, /* recursion_depth= */ 0) || !buf.empty() {
            *ret = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
    } else {
        if !eq(read_token(&raw mut str_), *HEADER.p()) {
            *ret = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
        if !parse_impl(&raw mut object, &raw mut str_, /* recursion_depth= */ 0) || !read_token(&raw mut str_).empty() {
            *ret = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
    }
    OptionalIRObject::construct_from_v(ret, &raw mut object);
}

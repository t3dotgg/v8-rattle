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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::imports::{simple_atod, str_append, str_append_with_b, str_cat};
use crate::lib::absl::strings::internal::str_format::bind::{
    FormatSpecTemplate, FormatSpecTemplate655355_262148, FormatSpecTemplate_2,
};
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
    NULLOPT, OptionalI32Array, OptionalI32Tuple, OptionalI32VectorTuple, OptionalMoveBaseI32TupleBool,
    OptionalMoveBaseI32TupleU8, OptionalMoveBaseI32Vector, OptionalMoveBaseIRObject, OptionalMoveBaseStringTupleString,
    OptionalMoveBaseU16Vector, OptionalMoveBaseU8Vector, OptionalStringBasicString, OptionalStringTuple,
    OptionalStringView, OptionalU8Array, __optional_destruct_base, __optional_move_base, nullopt_t, optional,
    optional_2,
};
use crate::lib::split_buffer::{SplitBufferConstructTransaction, __split_buffer};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::tuple::{
    Apply, TupleI32Optional, TupleI32OptionalBool, TupleI32OptionalI32Optional, TupleI32OptionalI32Vector,
    TupleI32U8U8, TupleI32U8U8Allocator, TupleStringBasicStringString, apply_6, apply_move, apply_move_tuple_ref,
    tuple, tuple_13, tuple_2,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::variant::{
    AccessBase, AssignmentMonostateUsize, Emplace_4, GetAlt_27, GetAlt_28, Visit, get_2, get_if_5, holds_alternative,
    monostate,
};
use crate::lib::vector::{
    VectorConstructTransaction, VectorI32Allocator, VectorIRObject, VectorU16Allocator, VectorWasmType, vector,
};
use crate::src::base::container_utils;
use crate::src::builtins::builtins_array_gen;
use crate::src::compiler::turboshaft::assembler::Call_2;
use crate::src::regexp::regexp_code_generator;
use crate::src::regexp::regexp_code_generator::Call;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    str_append_format_f64, str_append_format_i8, str_append_format_str,
};
use crate::test_::unittests::copies::lib::variant::VariantUsize;
use crate::third_party::fuzztest::src::fuzztest::domain_core;
use crate::third_party::fuzztest::src::fuzztest::domain_core::Call_3;
use crate::third_party::fuzztest::src::fuzztest::internal::meta;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::{
    Call_21, Call_5, Call_6, Call_7, Call_8,
};
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    ApplyIndex_5, apply_index_1, apply_index_16_3, apply_index_4_2,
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
    pub value: VariantUsize,
}

impl IRObject {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        VariantUsize::construct_copy(&raw mut (*this).value, &raw const (*p1).value);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        VariantUsize::construct_move(&raw mut (*this).value, &raw mut (*p1).value);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VariantUsize::destroy(&raw mut (*this).value); }
}

impl ConstructCopy<*const IRObject, 0, (), (), (), (), (), (), (), (), (), (), 0> for IRObject {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { IRObject::construct_copy(this, p1) }
}

impl ConstructCopy<*mut IRObject, 0, (), (), (), (), (), (), (), (), (), (), 0> for IRObject {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { IRObject::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for IRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IRObject::destroy(this) }
}

impl IRObject {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: VariantUsize::new() } }

    #[inline]
    pub unsafe fn with_v_bool(v: bool) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    #[inline]
    pub unsafe fn with_v_i8(v: i8) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    #[inline]
    pub unsafe fn with_v(v: usize) -> Self { Self { value: VariantUsize::from_move_usize(v) } }

    #[inline]
    pub unsafe fn with_v_2(v: i32) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    /// Accessors for scalars to simplify their use, and hide conversions when
    /// needed.
    /// Returns optional<T>, except when T is std::string it returns
    /// std::optional<absl::string_view> to avoid a copy.
    #[inline]
    pub unsafe fn get_scalar<T: Copy, const N: usize>(this: *const Self) -> optional<T>
    where
        AccessBase: GetAlt_27<N, T>,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    {
        let i = get_if_5::<VariantUsize, T, N>(&raw const (*this).value);
        if !i.is_null() {
            optional::<T>::from_v(*i)
        } else {
            <optional<T> as modules_fuzztest::New<nullopt_t, false, (), (), (), false>>::new(NULLOPT)
        }
    }

    /// Sets this node have the Scalar type T, and returns a mutable reference to
    /// the value.
    #[inline]
    pub unsafe fn mutable_scalar<T: Copy, const N: usize>(this: *mut Self) -> *mut T
    where
        AssignmentMonostateUsize: Emplace_4<T, N>,
        AccessBase: GetAlt_28<N, T>,
    {
        if !holds_alternative::<VariantUsize, N>(&raw const (*this).value) {
            VariantUsize::emplace::<T, N>(&raw mut (*this).value);
        }
        get_2::<VariantUsize, T, N, ()>(&raw mut (*this).value)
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
        *mut Self: Apply<IRObjectFromCorpusClosure<T>, *const T>,
    {
        // Must be a tuple like object.
        <*mut Self as Apply<IRObjectFromCorpusClosure<T>, *const T>>::apply(
            ret,
            &mut IRObjectFromCorpusClosure::<T> { _empty: 0, _of: std::marker::PhantomData },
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
        VectorIRObject::reserve_2(v, vector::<T, allocator<T>>::size(value));
        for elem in
            rt::each(vector::<T, allocator<T>>::begin_const(value).__i, vector::<T, allocator<T>>::end_const(value).__i)
        {
            {
                rt::temp!(t, Self);
                Self::from_corpus::<T>(t.p(), *elem);
                VectorIRObject::push_back_move_move_3(v, t.live());
            }
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn to_corpus<T: Copy>(this: *const Self) -> optional<T>
    where
        Self: GetScalar<T>,
        optional<T>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
    {
        let mut v = <Self as GetScalar<T>>::get_scalar(this);
        if v.to_bool() {
            return optional::from_v(*optional::<T>::deref_mut(&raw mut v));
        }
        <optional<T> as modules_fuzztest::New<nullopt_t, false, (), (), (), false>>::new(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_tuple<T: Copy, const N: usize, U: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const Self,
    ) where
        U: rt::Destroy,
        *mut U: ApplyIndex_5<IRObjectToCorpusClosure_2<T>, N, (), (), (), ()>,
        *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>:
            Apply<IRObjectToCorpusClosure<T>, *mut U>,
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
        <*mut U as ApplyIndex_5<IRObjectToCorpusClosure_2<T>, N, (), (), (), ()>>::apply_index(
            &raw mut parts,
            IRObjectToCorpusClosure_2::<T> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        let _parts = rt::guard(&raw mut parts);
        <*mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>> as Apply<
            IRObjectToCorpusClosure<T>,
            *mut U,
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
                vector::<T, allocator<T>>::insert_move(
                    &raw mut out,
                    __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(&raw mut out)),
                    optional::<T>::deref_mut_3(&raw mut inner),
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
    pub unsafe fn with_v_u8(v: u8) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    #[inline]
    pub unsafe fn with_v_u32(v: u32) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    #[inline]
    pub unsafe fn with_v_u16(v: u16) -> Self { Self { value: VariantUsize::from_move_usize(v as usize) } }

    #[inline]
    pub unsafe fn with_v_f64(v: f64) -> Self { Self { value: VariantUsize::from_move_f64(v) } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, v: *mut VariantUsize) {
        VariantUsize::construct_move(&raw mut (*this).value, v);
    }

    /// Returns true if it has subs, false otherwise.
    #[inline]
    pub unsafe fn has_subs(this: *const Self) -> bool { holds_alternative::<VariantUsize, 4>(&raw const (*this).value) }

    #[inline]
    pub unsafe fn get_scalar_bool(this: *const Self) -> optional<bool> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
        if !i.is_null() { optional::<bool>::from_v(*i != 0) } else { optional::<bool>::from_nullopt_t_bool(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_i8(this: *const Self) -> optional<i8> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
        if !i.is_null() { optional::<i8>::from_v(*i as i8) } else { optional::<i8>::from_nullopt_t_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_element_of_impl_corpus_type(this: *const Self) -> optional<usize> {
        let mut inner = Self::get_scalar::<usize, 1>(this);
        if inner.to_bool() {
            optional::<usize>::from_v(*optional::<usize>::deref_mut(&raw mut inner))
        } else {
            optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn get_scalar_i32(this: *const Self) -> optional<i32> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
        if !i.is_null() {
            optional::<i32>::from_v(*i as i32)
        } else {
            optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn get_scalar_string(this: *const Self) -> OptionalStringView {
        let mut out = OptionalStringView::new();
        let s = get_if_5::<VariantUsize, basic_string<i8>, 3>(&raw const (*this).value);
        if !s.is_null() {
            OptionalStringView::assign_v_string_view_string(&raw mut out, s);
        }
        out
    }

    #[inline]
    pub unsafe fn get_scalar_u8(this: *const Self) -> optional<u8> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
        if !i.is_null() { optional::<u8>::from_v(*i as u8) } else { optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u32(this: *const Self) -> optional<u32> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
        if !i.is_null() { optional::<u32>::from_v(*i as u32) } else { optional::<u32>::from_nullopt_t_u32(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u16(this: *const Self) -> optional<u16> {
        let i = get_if_5::<VariantUsize, usize, 1>(&raw const (*this).value);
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

    /// If this node contains subs, return it as a Span. Otherwise, nullopt.
    #[inline]
    pub unsafe fn subs(this: *const Self) -> optional<Span<Self>> {
        let i = get_if_5::<VariantUsize, VectorIRObject, 4>(&raw const (*this).value);
        if !i.is_null() {
            return optional::<Span<Self>>::from_v_ir_object(i);
        }
        // The empty vector is serialized the same way as the monostate: nothing.
        // Handle that case too.
        if holds_alternative::<VariantUsize, 0>(&raw const (*this).value) {
            return optional::from_v(<Span<Self>>::new());
        }
        optional::from_nullopt_t(NULLOPT)
    }

    /// Set this node to contain subs, and return a reference to the vector of
    /// them.
    /// Overwrites any existing data.
    #[inline]
    pub unsafe fn mutable_subs(this: *mut Self) -> *mut VectorIRObject {
        if !holds_alternative::<VariantUsize, 4>(&raw const (*this).value) {
            VariantUsize::emplace::<VectorIRObject, 4>(&raw mut (*this).value);
        }
        get_2::<VariantUsize, VectorIRObject, 4, ()>(&raw mut (*this).value)
    }

    #[inline]
    pub unsafe fn from_corpus_string(ret: *mut Self, value: *const basic_string<i8>) {
        {
            rt::temp!(t, VariantUsize);
            VariantUsize::construct::<*const basic_string<i8>, *const basic_string<i8>>(t.p(), value);
            Self::construct(ret, t.live());
        }
    }

    #[inline]
    pub unsafe fn from_corpus_u8(ret: *mut Self, value: *const VectorWasmType) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VariantUsize);
            VariantUsize::construct::<*mut basic_string<i8>, basic_string<i8>>(t_2.p(), {
                <basic_string<i8>>::construct_with_s_and_n(
                    t.p(),
                    VectorWasmType::data_const(value) as *const i8,
                    VectorWasmType::size(value),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            });
            Self::construct(ret, t_2.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectFromCorpusClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl IRObjectFromCorpusClosureI32Array {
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
        VectorIRObject::reserve_2(v, 4);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
            IRObject::from_corpus::<i32>(t_3.p(), *elem_3);
            VectorIRObject::push_back_move_move_3(v, t_3.live());
            IRObject::from_corpus::<i32>(t_4.p(), *elem_4);
            VectorIRObject::push_back_move_move_3(v, t_4.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosureU8 {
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
        VectorIRObject::reserve_2(v, 16);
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
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus::<u8>(t_2.p(), *elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
            IRObject::from_corpus::<u8>(t_3.p(), *elem_3);
            VectorIRObject::push_back_move_move_3(v, t_3.live());
            IRObject::from_corpus::<u8>(t_4.p(), *elem_4);
            VectorIRObject::push_back_move_move_3(v, t_4.live());
            IRObject::from_corpus::<u8>(t_5.p(), *elem_5);
            VectorIRObject::push_back_move_move_3(v, t_5.live());
            IRObject::from_corpus::<u8>(t_6.p(), *elem_6);
            VectorIRObject::push_back_move_move_3(v, t_6.live());
            IRObject::from_corpus::<u8>(t_7.p(), *elem_7);
            VectorIRObject::push_back_move_move_3(v, t_7.live());
            IRObject::from_corpus::<u8>(t_8.p(), *elem_8);
            VectorIRObject::push_back_move_move_3(v, t_8.live());
            IRObject::from_corpus::<u8>(t_9.p(), *elem_9);
            VectorIRObject::push_back_move_move_3(v, t_9.live());
            IRObject::from_corpus::<u8>(t_10.p(), *elem_10);
            VectorIRObject::push_back_move_move_3(v, t_10.live());
            IRObject::from_corpus::<u8>(t_11.p(), *elem_11);
            VectorIRObject::push_back_move_move_3(v, t_11.live());
            IRObject::from_corpus::<u8>(t_12.p(), *elem_12);
            VectorIRObject::push_back_move_move_3(v, t_12.live());
            IRObject::from_corpus::<u8>(t_13.p(), *elem_13);
            VectorIRObject::push_back_move_move_3(v, t_13.live());
            IRObject::from_corpus::<u8>(t_14.p(), *elem_14);
            VectorIRObject::push_back_move_move_3(v, t_14.live());
            IRObject::from_corpus::<u8>(t_15.p(), *elem_15);
            VectorIRObject::push_back_move_move_3(v, t_15.live());
            IRObject::from_corpus::<u8>(t_16.p(), *elem_16);
            VectorIRObject::push_back_move_move_3(v, t_16.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosure<TupleI32U8U8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const VectorWasmType,
        elem_4: *const bool,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 4);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            rt::temp!(t_4, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
            IRObject::from_corpus_u8(t_3.p(), elem_3);
            VectorIRObject::push_back_move_move_3(v, t_3.live());
            IRObject::from_corpus::<bool>(t_4.p(), *elem_4);
            VectorIRObject::push_back_move_move_3(v, t_4.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosure<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const VectorWasmType,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 3);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            rt::temp!(t_3, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
            IRObject::from_corpus_u8(t_3.p(), elem_3);
            VectorIRObject::push_back_move_move_3(v, t_3.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosure<tuple<i32>> {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const i32) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 1);
        {
            rt::temp!(t, IRObject);
            IRObject::from_corpus::<i32>(t.p(), *elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const basic_string<i8>,
        elem_2: *const basic_string<i8>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 2);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::from_corpus_string(t.p(), elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus_string(t_2.p(), elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosureString {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const basic_string<i8>) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 1);
        {
            rt::temp!(t, IRObject);
            IRObject::from_corpus_string(t.p(), elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObjectFromCorpusClosureI32VectorTuple {
    #[inline]
    pub unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const VectorI32Allocator, elem_2: *const i32) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = IRObject::mutable_subs(&raw mut obj);
        VectorIRObject::reserve_2(v, 2);
        {
            rt::temp!(t, IRObject);
            rt::temp!(t_2, IRObject);
            IRObject::from_corpus_vector::<i32>(t.p(), elem);
            VectorIRObject::push_back_move_move_3(v, t.live());
            IRObject::from_corpus::<i32>(t_2.p(), *elem_2);
            VectorIRObject::push_back_move_move_3(v, t_2.live());
        }
        IRObject::construct_move(ret, &raw mut obj);
    }
}

impl IRObject {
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
    pub unsafe fn to_corpus_i32_array(this: *const Self) -> OptionalI32Array {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != 4
        {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts = apply_index_4_2::<IRObjectToCorpusClosureI32Array, TupleI32OptionalI32Optional>(
            IRObjectToCorpusClosureI32Array { it: &raw mut it, _of: std::marker::PhantomData },
        );
        apply_6::<
            *mut IRObjectToCorpusClosureI32Array_2,
            *mut TupleI32OptionalI32Optional,
            OptionalI32Array,
            IRObjectToCorpusClosureI32Array_2,
            *mut TupleI32OptionalI32Optional,
            (),
            (),
            (),
            (),
            (),
        >(&mut IRObjectToCorpusClosureI32Array_2 { _empty: 0, _of: std::marker::PhantomData }, &raw mut parts)
    }

    #[inline]
    pub unsafe fn to_corpus_u8_array(this: *const Self) -> OptionalU8Array {
        // Must be a tuple like object.
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems)
            || (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).size() != 16
        {
            return OptionalU8Array::from_nullopt_t(NULLOPT);
        }
        let mut it = (*optional::<Span<Self>>::arrow_mut(&raw mut elems)).begin();
        let mut parts =
            apply_index_16_3::<IRObjectToCorpusClosureU8, tuple_13<optional<u8>>>(IRObjectToCorpusClosureU8 {
                it: &raw mut it,
                _of: std::marker::PhantomData,
            });
        apply_move_tuple_ref::<IRObjectToCorpusClosureU8_2, optional<u8>, OptionalU8Array>(
            &mut IRObjectToCorpusClosureU8_2 { _empty: 0, _of: std::marker::PhantomData },
            &raw mut parts,
        )
    }

    #[inline]
    pub unsafe fn to_corpus_string(ret: *mut OptionalStringBasicString, this: *const Self) {
        let mut v = Self::get_scalar_string(this);
        if OptionalStringView::to_bool_2(&raw const v) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_t(
                    t.p(),
                    *OptionalStringView::deref_mut_2(&raw mut v),
                    rt::zeroed!(allocator<i8>),
                );
                OptionalStringBasicString::construct_from_v(ret, t.live());
            }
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
        let mut parts = apply_index_1::<IRObjectToCorpusClosure_2<tuple<i32>>, tuple<optional<i32>>, (), ()>(
            IRObjectToCorpusClosure_2::<tuple<i32>> { it: &raw mut it, _of: std::marker::PhantomData },
        );
        apply_move::<
            IRObjectToCorpusClosure<tuple<i32>>,
            *mut tuple<optional<i32>>,
            OptionalI32Tuple,
            *mut optional<i32>,
            optional<i32>,
        >(
            &mut IRObjectToCorpusClosure::<tuple<i32>> { _empty: 0, _of: std::marker::PhantomData }, &raw mut parts
        )
    }

    #[inline]
    pub unsafe fn to_corpus_u8_vector(
        ret: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        this: *const Self,
    ) {
        let v = get_if_5::<VariantUsize, basic_string<i8>, 3>(&raw const (*this).value);
        if !v.is_null() {
            rt::scoped!(VectorWasmType, out = VectorWasmType::new());
            VectorWasmType::resize_usize_4(&raw mut out, <basic_string<i8>>::size(v));
            if !<basic_string<i8>>::empty(v) {
                rt::memcpy(
                    VectorWasmType::data(&raw mut out) as *mut rt::c_void,
                    <basic_string<i8>>::data(v) as *const rt::c_void,
                    <basic_string<i8>>::size(v),
                );
            }
            *ret = optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::from_v(&raw mut out);
            return;
        }
        let mut elems = Self::subs(this);
        if !optional::<Span<Self>>::to_bool_2(&raw const elems) {
            *ret = optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(VectorWasmType, out = VectorWasmType::new());
        let range = optional::<Span<Self>>::deref_mut_2(&raw mut elems);
        for elem in rt::each((*range).begin(), (*range).end()) {
            let mut inner = Self::to_corpus::<u8>(elem);
            if inner.to_bool() {
                VectorWasmType::insert_move_wrap_iter(
                    &raw mut out,
                    __wrap_iter::<*const u8>::from_ptr(VectorWasmType::end(&raw mut out)),
                    optional::<u8>::deref_mut_3(&raw mut inner),
                );
            } else {
                *ret = optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::from_nullopt_t(NULLOPT);
                return;
            }
        }
        *ret = optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::from_v(&raw mut out);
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

impl IRObjectToCorpusClosureU8 {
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
    ) -> tuple_13<optional<u8>> {
        let v = *(*this).it;
        *(*this).it = v.add(1);
        tuple_13::<optional<u8>>::with_u(
            IRObject::to_corpus::<u8>(v),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
            IRObject::to_corpus::<u8>({
                let v_2 = *(*this).it;
                *(*this).it = v_2.add(1);
                v_2
            }),
        )
    }
}

impl IRObjectToCorpusClosure_2<TupleI32U8U8> {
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
            rt::temp!(t, optional_2<VectorWasmType, OptionalMoveBaseU8Vector>);
            let v = *(*this).it;
            *(*this).it = v.add(1);
            TupleI32OptionalBool::construct_with_u_i32_optional(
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
                &mut IRObject::to_corpus::<bool>({
                    let v_2 = *(*this).it;
                    *(*this).it = v_2.add(1);
                    v_2
                }),
            );
        }
    }
}

impl IRObjectToCorpusClosureI32Array {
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
        TupleI32OptionalI32Optional::with_u(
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

impl IRObjectToCorpusClosure_2<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32Optional,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<VectorWasmType, OptionalMoveBaseU8Vector>);
            let v = *(*this).it;
            *(*this).it = v.add(1);
            TupleI32Optional::construct_with_u::<optional<i32>, optional<i32>>(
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

impl IRObjectToCorpusClosureI32VectorTuple {
    #[inline]
    pub unsafe fn call(
        ret: *mut TupleI32OptionalI32Vector,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>);
            IRObject::to_corpus_vector::<i32>(t.p(), {
                let v = *(*this).it;
                *(*this).it = v.add(1);
                v
            });
            TupleI32OptionalI32Vector::construct_with_u_move_3(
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
        ret: *mut tuple_2<OptionalStringBasicString, OptionalStringBasicString>,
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
            tuple_2::<OptionalStringBasicString, OptionalStringBasicString>::construct_with_u(ret, t.live(), {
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

impl IRObjectToCorpusClosureString {
    #[inline]
    pub unsafe fn call(ret: *mut tuple<OptionalStringBasicString>, this: *const Self, i: integral_constant<usize>) {
        {
            rt::temp!(t, OptionalStringBasicString);
            IRObject::to_corpus_string(t.p(), {
                let v = *(*this).it;
                *(*this).it = v.add(1);
                v
            });
            tuple::<OptionalStringBasicString>::construct_from_move(ret, t.live());
        }
    }
}

impl IRObjectToCorpusClosure_2<tuple<i32>> {
    #[inline]
    pub unsafe fn call(this: *const Self, i: integral_constant<usize>) -> tuple<optional<i32>> {
        let v = *(*this).it;
        *(*this).it = v.add(1);
        tuple::from_u_2(IRObject::to_corpus_i32(v))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectToCorpusClosure<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl IRObjectToCorpusClosureI32Array_2 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional<i32>,
        part_4: *mut optional<i32>,
    ) -> OptionalI32Array {
        if !(*part).to_bool() || (!(*part_2).to_bool() || (!(*part_3).to_bool() || !(*part_4).to_bool())) {
            return OptionalI32Array::from_nullopt_t(NULLOPT);
        }
        OptionalI32Array::from_v(array::<i32, 4> {
            __elems: [
                *optional::<i32>::deref_mut_3(part),
                *optional::<i32>::deref_mut_3(part_2),
                *optional::<i32>::deref_mut_3(part_3),
                *optional::<i32>::deref_mut_3(part_4),
            ],
        })
    }
}

impl IRObjectToCorpusClosure<TupleI32U8U8> {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool>,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        part_4: *mut optional<bool>,
    ) {
        if !(*part).to_bool()
            || (!(*part_2).to_bool()
                || (!optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::to_bool(part_3) || !(*part_4).to_bool()))
        {
            *ret = optional_2::<TupleI32U8U8, OptionalMoveBaseI32TupleBool>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            optional_2::<TupleI32U8U8, OptionalMoveBaseI32TupleBool>::from_v(
                &mut rt::scoped(TupleI32U8U8::with_u_i32(
                    *optional::<i32>::deref_mut_3(part),
                    *optional::<i32>::deref_mut_3(part_2),
                    optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::deref_mut_6(part_3),
                    optional::<bool>::deref_mut_3(part_4),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<TupleI32U8U8Allocator> {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
    ) {
        if !(*part).to_bool()
            || (!(*part_2).to_bool() || !optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::to_bool(part_3))
        {
            *ret = optional_2::<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            optional_2::<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>::from_v(
                &mut rt::scoped(TupleI32U8U8Allocator::with_u_i32(
                    *optional::<i32>::deref_mut_3(part),
                    *optional::<i32>::deref_mut_3(part_2),
                    optional_2::<VectorWasmType, OptionalMoveBaseU8Vector>::deref_mut_6(part_3),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosure<tuple<i32>> {
    #[inline]
    pub unsafe fn call(this: *const Self, part: *mut optional<i32>) -> OptionalI32Tuple {
        if !(*part).to_bool() {
            return OptionalI32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalI32Tuple::from_v_move(tuple::<i32>::from_u_2(*optional::<i32>::deref_mut_3(part)))
    }
}

impl IRObjectToCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        ret: *mut optional_2<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>,
        this: *const Self,
        part: *mut OptionalStringBasicString,
        part_2: *mut OptionalStringBasicString,
    ) {
        if !OptionalStringBasicString::to_bool(part) || !OptionalStringBasicString::to_bool(part_2) {
            *ret =
                optional_2::<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, TupleStringBasicStringString);
            TupleStringBasicStringString::construct_with_u(
                t.p(),
                OptionalStringBasicString::deref_mut_6(part),
                OptionalStringBasicString::deref_mut_6(part_2),
            );
            optional_2::<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>::construct_from_v(
                ret,
                t.live(),
            );
        }
    }
}

impl IRObjectToCorpusClosureString_2 {
    #[inline]
    pub unsafe fn call(ret: *mut OptionalStringTuple, this: *const Self, part: *mut OptionalStringBasicString) {
        if !OptionalStringBasicString::to_bool(part) {
            *ret = OptionalStringTuple::from_nullopt_t(NULLOPT);
            return;
        }
        {
            rt::temp!(t, tuple<basic_string<i8>>);
            tuple::<basic_string<i8>>::construct_from_move(t.p(), OptionalStringBasicString::deref_mut_6(part));
            OptionalStringTuple::construct_from_v(ret, t.live());
        }
    }
}

impl IRObjectToCorpusClosureI32VectorTuple_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut OptionalI32VectorTuple,
        this: *const Self,
        part: *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
        part_2: *mut optional<i32>,
    ) {
        if !optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::to_bool(part) || !(*part_2).to_bool() {
            *ret = OptionalI32VectorTuple::from_nullopt_t(NULLOPT);
            return;
        }
        *ret = {
            OptionalI32VectorTuple::from_v(
                &mut rt::scoped(tuple_2::<VectorI32Allocator, i32>::with_u_move::<*mut VectorI32Allocator>(
                    optional_2::<VectorI32Allocator, OptionalMoveBaseI32Vector>::deref_mut_6(part),
                    optional::<i32>::deref_mut_3(part_2),
                ))
                .0,
            )
        };
    }
}

impl IRObjectToCorpusClosureU8_2 {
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
    ) -> OptionalU8Array {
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
            return OptionalU8Array::from_nullopt_t(NULLOPT);
        }
        OptionalU8Array::from_v(array::<u8, 16> {
            __elems: [
                *optional::<u8>::deref_mut_3(part),
                *optional::<u8>::deref_mut_3(part_2),
                *optional::<u8>::deref_mut_3(part_3),
                *optional::<u8>::deref_mut_3(part_4),
                *optional::<u8>::deref_mut_3(part_5),
                *optional::<u8>::deref_mut_3(part_6),
                *optional::<u8>::deref_mut_3(part_7),
                *optional::<u8>::deref_mut_3(part_8),
                *optional::<u8>::deref_mut_3(part_9),
                *optional::<u8>::deref_mut_3(part_10),
                *optional::<u8>::deref_mut_3(part_11),
                *optional::<u8>::deref_mut_3(part_12),
                *optional::<u8>::deref_mut_3(part_13),
                *optional::<u8>::deref_mut_3(part_14),
                *optional::<u8>::deref_mut_3(part_15),
                *optional::<u8>::deref_mut_3(part_16),
            ],
        })
    }
}

impl rt::Destroy for IRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut IRObject) { IRObject::destroy(this) }
}

impl scope::New for IRObject {
    #[inline(always)]
    unsafe fn new() -> Self { IRObject::new() }
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> IRObject;
}

impl New<bool> for IRObject {
    #[inline(always)]
    unsafe fn new(v: bool) -> Self { IRObject::with_v_bool(v) }
}

impl New<i8> for IRObject {
    #[inline(always)]
    unsafe fn new(v: i8) -> Self { IRObject::with_v_i8(v) }
}

impl New<usize> for IRObject {
    #[inline(always)]
    unsafe fn new(v: usize) -> Self { IRObject::with_v(v) }
}

impl New<i32> for IRObject {
    #[inline(always)]
    unsafe fn new(v: i32) -> Self { IRObject::with_v_2(v) }
}

impl New<u8> for IRObject {
    #[inline(always)]
    unsafe fn new(v: u8) -> Self { IRObject::with_v_u8(v) }
}

impl New<u32> for IRObject {
    #[inline(always)]
    unsafe fn new(v: u32) -> Self { IRObject::with_v_u32(v) }
}

impl New<u16> for IRObject {
    #[inline(always)]
    unsafe fn new(v: u16) -> Self { IRObject::with_v_u16(v) }
}

impl New<f64> for IRObject {
    #[inline(always)]
    unsafe fn new(v: f64) -> Self { IRObject::with_v_f64(v) }
}

pub trait GetScalar<T>: Sized {
    unsafe fn get_scalar(this: *const IRObject) -> optional<T>;
}

impl GetScalar<bool> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<bool> { IRObject::get_scalar_bool(this) }
}

impl GetScalar<i8> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<i8> { IRObject::get_scalar_i8(this) }
}

impl GetScalar<f64> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<f64> { IRObject::get_scalar::<f64, 2>(this) }
}

impl GetScalar<usize> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<usize> { IRObject::get_scalar::<usize, 1>(this) }
}

impl GetScalar<u8> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<u8> { IRObject::get_scalar_u8(this) }
}

impl GetScalar<u32> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<u32> { IRObject::get_scalar_u32(this) }
}

impl GetScalar<u16> for IRObject {
    #[inline(always)]
    unsafe fn get_scalar(this: *const Self) -> optional<u16> { IRObject::get_scalar_u16(this) }
}

pub trait FromCorpus<T>: Sized {
    unsafe fn from_corpus(ret: *mut IRObject, value: *const T);
}

impl FromCorpus<basic_string<i8>> for IRObject {
    #[inline(always)]
    unsafe fn from_corpus(ret: *mut Self, value: *const basic_string<i8>) { IRObject::from_corpus_string(ret, value) }
}

impl<T: Copy> FromCorpus<vector<T, allocator<T>>> for IRObject
where
    Self: New<T>,
{
    #[inline(always)]
    unsafe fn from_corpus(ret: *mut Self, value: *const vector<T, allocator<T>>) {
        IRObject::from_corpus_vector::<T>(ret, value)
    }
}

pub type IRObjectFromCorpusClosureI32Array = IRObjectFromCorpusClosure<array<i32, 4>>;

pub type IRObjectFromCorpusClosureI32VectorTuple = IRObjectFromCorpusClosure<tuple_2<VectorI32Allocator, i32>>;

pub type IRObjectFromCorpusClosureU8 = IRObjectFromCorpusClosure<array<u8, 16>>;

pub type IRObjectFromCorpusClosureString = IRObjectFromCorpusClosure<tuple<basic_string<i8>>>;

impl Call_7<IRObject, *const i32, *const i32, *const i32, *const i32, i32, i32, i32, i32>
    for IRObjectFromCorpusClosureI32Array
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const i32,
        elem_4: *const i32,
    ) {
        IRObjectFromCorpusClosureI32Array::call(ret, this, elem, elem_2, elem_3, elem_4)
    }
}

impl Call_7<IRObject, *const i32, *const i32, *const VectorWasmType, *const bool, i32, i32, VectorWasmType, bool>
    for IRObjectFromCorpusClosure<TupleI32U8U8>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const VectorWasmType,
        elem_4: *const bool,
    ) {
        IRObjectFromCorpusClosure::<TupleI32U8U8>::call(ret, this, elem, elem_2, elem_3, elem_4)
    }
}

impl Call_8<IRObject, *const i32, *const i32, *const VectorWasmType, i32, i32, VectorWasmType>
    for IRObjectFromCorpusClosure<TupleI32U8U8Allocator>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const i32,
        elem_2: *const i32,
        elem_3: *const VectorWasmType,
    ) {
        IRObjectFromCorpusClosure::<TupleI32U8U8Allocator>::call(ret, this, elem, elem_2, elem_3)
    }
}

impl Call_2<IRObject, *const i32, i32> for IRObjectFromCorpusClosure<tuple<i32>> {
    #[inline(always)]
    unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const i32) {
        IRObjectFromCorpusClosure::<tuple<i32>>::call(ret, this, elem)
    }
}

impl Call<IRObject, *const basic_string<i8>, *const basic_string<i8>, basic_string<i8>, basic_string<i8>>
    for IRObjectFromCorpusClosure<TupleStringBasicStringString>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut IRObject,
        this: *const Self,
        elem: *const basic_string<i8>,
        elem_2: *const basic_string<i8>,
    ) {
        IRObjectFromCorpusClosure::<TupleStringBasicStringString>::call(ret, this, elem, elem_2)
    }
}

impl Call_2<IRObject, *const basic_string<i8>, basic_string<i8>> for IRObjectFromCorpusClosureString {
    #[inline(always)]
    unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const basic_string<i8>) {
        IRObjectFromCorpusClosureString::call(ret, this, elem)
    }
}

impl Call<IRObject, *const VectorI32Allocator, *const i32, VectorI32Allocator, i32>
    for IRObjectFromCorpusClosureI32VectorTuple
{
    #[inline(always)]
    unsafe fn call(ret: *mut IRObject, this: *const Self, elem: *const VectorI32Allocator, elem_2: *const i32) {
        IRObjectFromCorpusClosureI32VectorTuple::call(ret, this, elem, elem_2)
    }
}

pub trait ToCorpus<T>: Sized {
    unsafe fn to_corpus(this: *const IRObject) -> optional<T>;
}

pub trait ToCorpus_2<T>: Sized {
    unsafe fn to_corpus(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *const IRObject,
    );
}

impl ToCorpus<bool> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<bool> { IRObject::to_corpus::<bool>(this) }
}

impl ToCorpus<i8> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<i8> { IRObject::to_corpus::<i8>(this) }
}

impl ToCorpus<f64> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<f64> { IRObject::to_corpus::<f64>(this) }
}

impl ToCorpus<u8> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<u8> { IRObject::to_corpus::<u8>(this) }
}

impl ToCorpus<u32> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<u32> { IRObject::to_corpus::<u32>(this) }
}

impl ToCorpus<usize> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<usize> { IRObject::to_corpus::<usize>(this) }
}

impl ToCorpus<u16> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<u16> { IRObject::to_corpus::<u16>(this) }
}

impl ToCorpus<i32> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(this: *const Self) -> optional<i32> { IRObject::to_corpus_i32(this) }
}

impl ToCorpus_2<basic_string<i8>> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(ret: *mut OptionalStringBasicString, this: *const Self) {
        IRObject::to_corpus_string(ret, this)
    }
}

impl ToCorpus_2<VectorI32Allocator> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(ret: *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>, this: *const Self) {
        IRObject::to_corpus_vector::<i32>(ret, this)
    }
}

impl ToCorpus_2<VectorU16Allocator> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(ret: *mut optional_2<VectorU16Allocator, OptionalMoveBaseU16Vector>, this: *const Self) {
        IRObject::to_corpus_vector::<u16>(ret, this)
    }
}

impl ToCorpus_2<VectorWasmType> for IRObject {
    #[inline(always)]
    unsafe fn to_corpus(ret: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>, this: *const Self) {
        IRObject::to_corpus_u8_vector(ret, this)
    }
}

pub type IRObjectToCorpusClosureI32Array = IRObjectToCorpusClosure_2<array<i32, 4>>;

pub type IRObjectToCorpusClosureI32VectorTuple = IRObjectToCorpusClosure_2<tuple_2<VectorI32Allocator, i32>>;

pub type IRObjectToCorpusClosureString = IRObjectToCorpusClosure_2<tuple<basic_string<i8>>>;

pub type IRObjectToCorpusClosureU8 = IRObjectToCorpusClosure_2<array<u8, 16>>;

impl meta::Call_2<tuple_13<optional<u8>>> for IRObjectToCorpusClosureU8 {
    #[inline(always)]
    unsafe fn call(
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
    ) -> tuple_13<optional<u8>> {
        IRObjectToCorpusClosureU8::call(
            this, i, i_2, i_3, i_4, i_5, i_6, i_7, i_8, i_9, i_10, i_11, i_12, i_13, i_14, i_15, i_16,
        )
    }
}

impl Call_3<TupleI32OptionalBool> for IRObjectToCorpusClosure_2<TupleI32U8U8> {
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleI32OptionalBool,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        IRObjectToCorpusClosure_2::<TupleI32U8U8>::call(ret, this, i, i_2, i_3, i_4)
    }
}

impl aggregate_of_impl::Call_3<TupleI32OptionalI32Optional> for IRObjectToCorpusClosureI32Array {
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleI32OptionalI32Optional {
        IRObjectToCorpusClosureI32Array::call(this, i, i_2, i_3, i_4)
    }
}

impl domain_core::Call_2<TupleI32Optional, ()> for IRObjectToCorpusClosure_2<TupleI32U8U8Allocator> {
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleI32Optional,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        IRObjectToCorpusClosure_2::<TupleI32U8U8Allocator>::call(ret, this, i, i_2, i_3)
    }
}

impl domain_core::Call<TupleI32OptionalI32Vector, (), ()> for IRObjectToCorpusClosureI32VectorTuple {
    #[inline(always)]
    unsafe fn call(
        ret: *mut TupleI32OptionalI32Vector,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        IRObjectToCorpusClosureI32VectorTuple::call(ret, this, i, i_2)
    }
}

impl domain_core::Call<tuple_2<OptionalStringBasicString, OptionalStringBasicString>, (), ()>
    for IRObjectToCorpusClosure_2<TupleStringBasicStringString>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut tuple_2<OptionalStringBasicString, OptionalStringBasicString>,
        this: *const Self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        IRObjectToCorpusClosure_2::<TupleStringBasicStringString>::call(ret, this, i, i_2)
    }
}

impl Call_6<tuple<OptionalStringBasicString>, (), (), (), ()> for IRObjectToCorpusClosureString {
    #[inline(always)]
    unsafe fn call(ret: *mut tuple<OptionalStringBasicString>, this: *const Self, i: integral_constant<usize>) {
        IRObjectToCorpusClosureString::call(ret, this, i)
    }
}

impl Call_5<tuple<optional<i32>>, (), ()> for IRObjectToCorpusClosure_2<tuple<i32>> {
    #[inline(always)]
    unsafe fn call(this: *const Self, i: integral_constant<usize>) -> tuple<optional<i32>> {
        IRObjectToCorpusClosure_2::<tuple<i32>>::call(this, i)
    }
}

pub type IRObjectToCorpusClosureU8_2 = IRObjectToCorpusClosure<array<u8, 16>>;

pub type IRObjectToCorpusClosureI32Array_2 = IRObjectToCorpusClosure<array<i32, 4>>;

pub type IRObjectToCorpusClosureI32VectorTuple_2 = IRObjectToCorpusClosure<tuple_2<VectorI32Allocator, i32>>;

pub type IRObjectToCorpusClosureString_2 = IRObjectToCorpusClosure<tuple<basic_string<i8>>>;

impl
    regexp_code_generator::Call_2<
        *mut optional<i32>,
        *mut optional<i32>,
        *mut optional<i32>,
        OptionalI32Array,
        optional<i32>,
        optional<i32>,
        optional<i32>,
    > for IRObjectToCorpusClosureI32Array_2
{
    #[inline(always)]
    unsafe fn call(
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional<i32>,
        part_4: *mut optional<i32>,
    ) -> OptionalI32Array {
        IRObjectToCorpusClosureI32Array_2::call(this, part, part_2, part_3, part_4)
    }
}

impl
    Call_7<
        optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool>,
        *mut optional<i32>,
        *mut optional<i32>,
        *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        *mut optional<bool>,
        optional<i32>,
        optional<i32>,
        optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        optional<bool>,
    > for IRObjectToCorpusClosure<TupleI32U8U8>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleI32U8U8, OptionalMoveBaseI32TupleBool>,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        part_4: *mut optional<bool>,
    ) {
        IRObjectToCorpusClosure::<TupleI32U8U8>::call(ret, this, part, part_2, part_3, part_4)
    }
}

impl
    Call_8<
        optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>,
        *mut optional<i32>,
        *mut optional<i32>,
        *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
        optional<i32>,
        optional<i32>,
        optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
    > for IRObjectToCorpusClosure<TupleI32U8U8Allocator>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleI32U8U8Allocator, OptionalMoveBaseI32TupleU8>,
        this: *const Self,
        part: *mut optional<i32>,
        part_2: *mut optional<i32>,
        part_3: *mut optional_2<VectorWasmType, OptionalMoveBaseU8Vector>,
    ) {
        IRObjectToCorpusClosure::<TupleI32U8U8Allocator>::call(ret, this, part, part_2, part_3)
    }
}

impl container_utils::Call<*mut optional<i32>, OptionalI32Tuple, optional<i32>, 0, 0, 0>
    for IRObjectToCorpusClosure<tuple<i32>>
{
    #[inline(always)]
    unsafe fn call(this: *const Self, part: *mut optional<i32>) -> OptionalI32Tuple {
        IRObjectToCorpusClosure::<tuple<i32>>::call(this, part)
    }
}

impl
    Call<
        optional_2<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>,
        *mut OptionalStringBasicString,
        *mut OptionalStringBasicString,
        OptionalStringBasicString,
        OptionalStringBasicString,
    > for IRObjectToCorpusClosure<TupleStringBasicStringString>
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut optional_2<TupleStringBasicStringString, OptionalMoveBaseStringTupleString>,
        this: *const Self,
        part: *mut OptionalStringBasicString,
        part_2: *mut OptionalStringBasicString,
    ) {
        IRObjectToCorpusClosure::<TupleStringBasicStringString>::call(ret, this, part, part_2)
    }
}

impl Call_2<OptionalStringTuple, *mut OptionalStringBasicString, OptionalStringBasicString>
    for IRObjectToCorpusClosureString_2
{
    #[inline(always)]
    unsafe fn call(ret: *mut OptionalStringTuple, this: *const Self, part: *mut OptionalStringBasicString) {
        IRObjectToCorpusClosureString_2::call(ret, this, part)
    }
}

impl
    Call<
        OptionalI32VectorTuple,
        *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
        *mut optional<i32>,
        optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
        optional<i32>,
    > for IRObjectToCorpusClosureI32VectorTuple_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut OptionalI32VectorTuple,
        this: *const Self,
        part: *mut optional_2<VectorI32Allocator, OptionalMoveBaseI32Vector>,
        part_2: *mut optional<i32>,
    ) {
        IRObjectToCorpusClosureI32VectorTuple_2::call(ret, this, part, part_2)
    }
}

impl Call_21<optional<u8>, OptionalU8Array> for IRObjectToCorpusClosureU8_2 {
    #[inline(always)]
    unsafe fn call(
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
    ) -> OptionalU8Array {
        IRObjectToCorpusClosureU8_2::call(
            this, part, part_2, part_3, part_4, part_5, part_6, part_7, part_8, part_9, part_10, part_11, part_12,
            part_13, part_14, part_15, part_16,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputVisitor {
    pub indent: i32,
    pub out: *mut basic_string<i8>,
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
            &FormatSpecTemplate_2::<655355, 0x9fe00>::new(c"d: %.*g".as_ptr()),
            MAX_DIGITS10_F64_STATIC.p(),
            &raw const value,
        );
    }

    #[inline]
    pub unsafe fn call_string(this: *const Self, value: *const basic_string<i8>) {
        str_append((*this).out, &AlphaNum::new(c"s: \"".as_ptr()));
        for c in rt::values(<basic_string<i8>>::begin_const(value).__i, <basic_string<i8>>::end_const(value).__i) {
            if isprint(c as i32) != 0 && c != 92 && c as u8 != b'"' {
                <basic_string<i8>>::append_usize((*this).out, 1, c);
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
    pub unsafe fn call_ir_object(this: *const Self, value: *const VectorIRObject) {
        for sub in rt::each(VectorIRObject::begin_const(value).__i, VectorIRObject::end_const(value).__i) {
            let has_subs = IRObject::has_subs(sub);
            str_append_format_i8(
                (*this).out,
                &FormatSpecTemplate655355_262148::new(c"%*ssub {%s".as_ptr()),
                &raw const (*this).indent,
                rt::EMPTY.as_ptr() as *const [i8; 1],
                if has_subs { rt::literal(b"\n\0") } else { rt::literal(b" \0") },
            );
            IRObject::visit::<Self>(sub, &mut Self { indent: (*this).indent.wrapping_add(2), out: (*this).out });
            str_append_format_str(
                (*this).out,
                &FormatSpecTemplate_2::<655355, 262148>::new(c"%*s}\n".as_ptr()),
                &if has_subs { (*this).indent } else { 0 },
                if has_subs { rt::EMPTY.as_ptr() } else { c" ".as_ptr() },
            );
        }
    }
}

impl builtins_array_gen::Call<usize, ()> for OutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: usize) { OutputVisitor::call(this, value) }
}

impl builtins_array_gen::Call<f64, ()> for OutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: f64) { OutputVisitor::call_f64(this, value) }
}

impl builtins_array_gen::Call<*const basic_string<i8>, ()> for OutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *const basic_string<i8>) { OutputVisitor::call_string(this, value) }
}

impl builtins_array_gen::Call<*const VectorIRObject, ()> for OutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *const VectorIRObject) { OutputVisitor::call_ir_object(this, value) }
}

pub static HEADER: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"FUZZTESTv1".as_ptr(),
        __size: 10,
        _of: std::marker::PhantomData,
    });

pub unsafe fn read_token(in_: *mut basic_string_view<i8, CharTraitsI8>) -> basic_string_view<i8, CharTraitsI8> {
    while !(*in_).empty() && isspace(*(*in_).index(0) as i32) != 0 {
        basic_string_view::<i8, CharTraitsI8>::remove_prefix(in_, 1);
    }
    if (*in_).empty() {
        return *in_;
    }
    let mut end: usize = 1;
    let is_literal = ReadTokenClosure { _empty: 0 };
    if ReadTokenClosure::call(&raw const is_literal, *(*in_).index(0)) {
        while end < (*in_).size() && ReadTokenClosure::call(&raw const is_literal, *(*in_).index(end)) {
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
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(in_, end);
    res
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReadTokenClosure {
    pub _empty: u8,
}

impl ReadTokenClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool {
        isalnum(c as i32) != 0 || c as u8 == b'+' || c as u8 == b'-' || c as u8 == b'.'
    }
}

pub unsafe fn read_scalar(out: *mut usize, value: basic_string_view<i8, CharTraitsI8>) -> bool {
    simple_atoi::<usize>(value, out)
}

pub unsafe fn read_scalar_f64(out: *mut f64, value: basic_string_view<i8, CharTraitsI8>) -> bool {
    simple_atod(value, out)
}

pub unsafe fn read_scalar_string(out: *mut basic_string<i8>, mut value: basic_string_view<i8, CharTraitsI8>) -> bool {
    if value.empty() || *value.index(0) as u8 != b'"' {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut value, 1);
    if value.empty() || *value.back() as u8 != b'"' {
        return false;
    }
    basic_string_view::<i8, CharTraitsI8>::remove_suffix(&raw mut value, 1);
    while !value.empty() {
        if *value.index(0) != 92 {
            <basic_string<i8>>::add_assign_i8(out, *value.index(0));
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut value, 1);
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
            <basic_string<i8>>::add_assign_i8(out, v as i8);
            basic_string_view::<i8, CharTraitsI8>::remove_prefix(&raw mut value, 4);
        }
    }
    true
}

pub const MAX_PARSE_RECURSION_DEPTH: i32 = 128;

pub unsafe fn parse_impl(
    obj: *mut IRObject,
    str_: *mut basic_string_view<i8, CharTraitsI8>,
    recursion_depth: i32,
) -> bool {
    if recursion_depth > MAX_PARSE_RECURSION_DEPTH {
        return false;
    }
    let mut key = read_token(str_);
    if key.empty()
        || eq(
            key,
            basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        )
    {
        // The object is empty. Put the token back and return.
        *str_ = basic_string_view::<i8, CharTraitsI8>::with_s(
            key.data(),
            rt::ptr_diff((*str_).data().add((*str_).size()), key.data()) as usize,
        );
        return true;
    }
    if eq(
        key,
        basic_string_view::<i8, CharTraitsI8> { __data: c"sub".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) {
        let v = IRObject::mutable_subs(obj);
        loop {
            if !eq(
                read_token(str_),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"{".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return false;
            }
            if !parse_impl(VectorIRObject::emplace_back_2(v), str_, recursion_depth + 1) {
                return false;
            }
            if !eq(
                read_token(str_),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"}".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return false;
            }
            key = read_token(str_);
            if !eq(
                key,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"sub".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
        }
        // We are done reading this repeated sub.
        // Put the token back for the caller.
        *str_ = basic_string_view::<i8, CharTraitsI8>::with_s(
            key.data(),
            rt::ptr_diff((*str_).data().add((*str_).size()), key.data()) as usize,
        );
        true
    } else {
        if !eq(
            read_token(str_),
            basic_string_view::<i8, CharTraitsI8> { __data: c":".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return false;
        }
        let value = read_token(str_);
        if eq(
            key,
            basic_string_view::<i8, CharTraitsI8> { __data: c"i".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            read_scalar(IRObject::mutable_scalar::<usize, 1>(obj), value)
        } else if eq(
            key,
            basic_string_view::<i8, CharTraitsI8> { __data: c"d".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            read_scalar_f64(IRObject::mutable_scalar::<f64, 2>(obj), value)
        } else if eq(
            key,
            basic_string_view::<i8, CharTraitsI8> { __data: c"s".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            read_scalar_string(IRObject::mutable_scalar::<basic_string<i8>, 3>(obj), value)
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
    pub const fn binary_format_header(number: i8) -> Self {
        if !matches!(number, 0..=4) {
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
    pub unsafe fn call_string(this: *const Self, value: *const basic_string<i8>) {
        let size = <basic_string<i8>>::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::String as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
            rt::memcpy(
                (*this).buf.add(*(*this).offset).add(1).add(size_of::<usize>()) as *mut rt::c_void,
                <basic_string<i8>>::data(value) as *const rt::c_void,
                size,
            );
        }
        *(*this).offset = (*(*this).offset).wrapping_add((1 + size_of::<usize>()).wrapping_add(size));
    }

    #[inline]
    pub unsafe fn call_ir_object(this: *const Self, value: *const VectorIRObject) {
        let size = VectorIRObject::size(value);
        if !(*this).buf.is_null() {
            *(*this).buf.add(*(*this).offset) = BinaryFormatHeader::Object as i8;
            ((*this).buf.add(*(*this).offset).add(1) as *mut usize).write_unaligned(size);
        }
        *(*this).offset = (*(*this).offset).wrapping_add(1 + size_of::<usize>());
        for sub in rt::each(VectorIRObject::begin_const(value).__i, VectorIRObject::end_const(value).__i) {
            IRObject::visit::<Self>(sub, &mut Self { buf: (*this).buf, offset: (*this).offset });
        }
    }
}

impl builtins_array_gen::Call<monostate, ()> for BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, p1: monostate) { BinaryOutputVisitor::call(this, p1) }
}

impl builtins_array_gen::Call<usize, ()> for BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: usize) { BinaryOutputVisitor::call_usize(this, value) }
}

impl builtins_array_gen::Call<f64, ()> for BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: f64) { BinaryOutputVisitor::call_f64(this, value) }
}

impl builtins_array_gen::Call<*const basic_string<i8>, ()> for BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *const basic_string<i8>) { BinaryOutputVisitor::call_string(this, value) }
}

impl builtins_array_gen::Call<*const VectorIRObject, ()> for BinaryOutputVisitor {
    #[inline(always)]
    unsafe fn call(this: *const Self, value: *const VectorIRObject) { BinaryOutputVisitor::call_ir_object(this, value) }
}

pub static BINARY_HEADER: rt::Const<basic_string_view<i8, CharTraitsI8>> =
    rt::Const::new(basic_string_view::<i8, CharTraitsI8> {
        __data: c"FUZZTESTv1b".as_ptr(),
        __size: 11,
        _of: std::marker::PhantomData,
    });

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
    let h = BinaryFormatHeader::binary_format_header(*(*buf).str_.add(0));
    BinaryParseBuf::advance(buf, 1);
    match h {
        BinaryFormatHeader::Empty => true,
        BinaryFormatHeader::UInt64 => {
            if (*buf).size < size_of::<usize>() {
                return false;
            }
            let t = IRObject::mutable_scalar::<usize, 1>(obj);
            *t = ((*buf).str_ as *const usize).read_unaligned();
            BinaryParseBuf::advance(buf, size_of::<usize>());
            true
        }
        BinaryFormatHeader::Double => {
            if (*buf).size < size_of::<f64>() {
                return false;
            }
            let t = IRObject::mutable_scalar::<f64, 2>(obj);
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
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s_and_n(t.p(), (*buf).str_, str_size, rt::zeroed!(allocator<i8>));
                let a = t.live();
                <basic_string<i8>>::assign_move(IRObject::mutable_scalar::<basic_string<i8>, 3>(obj), a);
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
            VectorIRObject::reserve_2(v, vec_size);
            let mut i: usize = 0;
            while i < vec_size {
                if !binary_parse(VectorIRObject::emplace_back_2(v), buf, recursion_depth + 1) {
                    return false;
                }
                i += 1;
            }
            true
        }
    }
}

pub unsafe fn is_in_binary_format(str_: basic_string_view<i8, CharTraitsI8>) -> bool {
    // Not using absl::string_view or std::memcmp because they could be
    // instrumented and using them could pollute coverage.
    str_.size() >= 11
        && rt::memcmp(str_.data() as *const rt::c_void, (*BINARY_HEADER.p()).data() as *const rt::c_void, 11usize) == 0
}

/// Serializes `obj` as a string. This is used to persist the object on
/// files for reproducing bugs later.
pub unsafe fn serialize_ir_object(ret: *mut basic_string<i8>, obj: *const IRObject, binary_format: bool) {
    if binary_format {
        let mut offset: usize = 11;
        // Determine the output size before writing to the output to avoid
        // reallocation.
        // buf=
        IRObject::visit::<BinaryOutputVisitor>(
            obj,
            &mut BinaryOutputVisitor { buf: std::ptr::null_mut::<i8>(), offset: &raw mut offset },
        );
        <basic_string<i8>>::construct(ret);
        let _out = rt::guard(ret);
        <basic_string<i8>>::resize(ret, offset);
        rt::memcpy_inline(
            <basic_string<i8>>::data_mut(ret) as *mut rt::c_void,
            (*BINARY_HEADER.p()).data() as *const rt::c_void,
            11usize,
        );
        offset = 11;
        IRObject::visit::<BinaryOutputVisitor>(
            obj,
            &mut BinaryOutputVisitor { buf: <basic_string<i8>>::data_mut(ret), offset: &raw mut offset },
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
pub unsafe fn parse_ir_object(
    ret: *mut optional_2<IRObject, OptionalMoveBaseIRObject>,
    mut str_: basic_string_view<i8, CharTraitsI8>,
) {
    rt::scoped!(IRObject, object = IRObject::new());
    if is_in_binary_format(str_) {
        let mut buf = BinaryParseBuf { str_: str_.data(), size: str_.size() };
        BinaryParseBuf::advance(&raw mut buf, 11);
        if !binary_parse(&raw mut object, &raw mut buf, /* recursion_depth= */ 0) || !buf.empty() {
            *ret = optional_2::<IRObject, OptionalMoveBaseIRObject>::from_nullopt_t(NULLOPT);
            return;
        }
    } else {
        if !eq(read_token(&raw mut str_), *HEADER.p()) {
            *ret = optional_2::<IRObject, OptionalMoveBaseIRObject>::from_nullopt_t(NULLOPT);
            return;
        }
        if !parse_impl(&raw mut object, &raw mut str_, /* recursion_depth= */ 0) || !read_token(&raw mut str_).empty() {
            *ret = optional_2::<IRObject, OptionalMoveBaseIRObject>::from_nullopt_t(NULLOPT);
            return;
        }
    }
    optional_2::<IRObject, OptionalMoveBaseIRObject>::construct_from_v(ret, &raw mut object);
}

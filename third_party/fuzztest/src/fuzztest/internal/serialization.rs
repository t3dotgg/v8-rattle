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

use std::marker::PhantomData;
use crate::imports::{simple_atod, str_append, str_append_with_alpha_num, str_cat};
use crate::include::v8_maybe;
use crate::lib::optional;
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
    OptionalU8Vector, __optional_destruct_base, __optional_move_assign_base, __optional_move_base, optional_2,
    optional_3,
};
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::tuple::{
    TupleI32I32U8, TupleI32I32U8Allocator, TupleI32OptionalBool, TupleI32OptionalI32, TupleI32OptionalI32Optional,
    TupleOptional, TupleOptionalOptional, TupleOptionalOptional_2, TupleOptional_2, apply, apply_6,
    apply_move_tuple_ref, tuple_16, tuple_1_2,
};
use crate::lib::type_traits::{
    CallWith2Elem, CallWith2Part, CallWith4Elem, CallWithElem, CallWithValue, CallWithValueIrObject, integral_constant,
};
use crate::lib::variant::{
    AccessBase, GetAlt, ImplUsize, UnionStringBasicString, __copy_assignment, __copy_constructor, get_if_2, get_mut_2,
    holds_alternative, monostate, variant,
};
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::absl::strings::str_format::{
    str_append_format_f64, str_append_format_i8, str_append_format_str,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleI32VectorI32, TupleStringBasicStringI8, TupleStringBasicStringString,
};
use crate::test_::unittests::copies::lib::variant::{TraitsF64, UnionMonostateAvailable};
use crate::third_party::fuzztest::src::fuzztest::domain_core::ApplyIndex;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::FromCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::domain_base::ToCorpus;
use crate::third_party::fuzztest::src::fuzztest::internal::meta::{
    CallWithUsize_11, apply_index_1, apply_index_16_3, apply_index_4_3,
};
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) { self.value.construct_copy(other.value.p()); }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) { self.value.construct_move(other.value.p()); }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { value: variant::new() } }

    #[inline]
    pub unsafe fn with_value_bool(v: bool) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    #[inline]
    pub unsafe fn with_value_i8(v: i8) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    #[inline]
    pub unsafe fn with_value(v: usize) -> Self { Self { value: variant::from_arg_1::<_, usize>(v) } }

    #[inline]
    pub unsafe fn with_value_2(v: i32) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    /// Accessors for scalars to simplify their use, and hide conversions when
    /// needed.
    /// Returns optional<T>, except when T is std::string it returns
    /// std::optional<absl::string_view> to avoid a copy.
    #[inline]
    pub unsafe fn get_scalar<T: Copy, const N: usize>(&self) -> optional_2<T>
    where
        AccessBase: GetAlt<
                __copy_assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
                N,
                T,
                Ptr<ImplUsize>,
                (),
            >,
        __optional_move_assign_base<T>: optional::New,
    {
        let i = get_if_2::<T, _, N, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i) } else { optional_2::<T>::from_nullopt_t(NULLOPT) }
    }

    /// Sets this node have the Scalar type T, and returns a mutable reference to
    /// the value.
    #[inline]
    pub unsafe fn mutable_scalar<T: Copy, const N: usize, U: Copy>(&self) -> Ptr<T>
    where
        variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>: Emplace<T, N>,
        AccessBase: GetAlt<
                __copy_assignment<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>,
                N,
                T,
                Ptr<ImplUsize>,
                U,
            >,
    {
        if !holds_alternative::<_, N>(self.value.p()) {
            <variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>> as Emplace<T, N>>::emplace(
                &self.value,
            );
        }
        get_mut_2::<T, _, N, U>(self.value.p())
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
    pub unsafe fn from_corpus<T: Copy>(ret: Ptr<Self>, value: T)
    where
        Self: New<T>,
    {
        *ret.m() = <Self as New<T>>::new(value);
    }

    #[inline]
    pub unsafe fn from_corpus_2<T: Copy>(ret: Ptr<Self>, value: Ptr<T>)
    where
        Ptr<Self>: Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>,
    {
        // Must be a tuple like object.
        <Ptr<Self> as Apply<FromCorpusClosure<T>, T, Ptr<T>, 0, 0>>::apply(
            ret,
            Ptr::to(&mut FromCorpusClosure::<T> { _empty: 0, _of: PhantomData }),
            value,
        );
    }

    #[inline]
    pub unsafe fn from_corpus_vector<T: Copy>(ret: Ptr<Self>, value: Ptr<vector<T, allocator<T>>>)
    where
        Self: New<T>,
    {
        *ret.m() = Self::new();
        let _obj = rt::guard(ret);
        let v = ret.mutable_subs();
        v.reserve_2(value.size());
        for elem in rt::each(value.begin().__i, value.end().__i) {
            rt::object!(Self, t = Self::from_corpus::<T>(*elem));
            v.push_back_move_2(t);
        }
        core::mem::forget(_obj);
    }

    #[inline]
    pub unsafe fn to_corpus<T: Copy>(&self) -> optional_2<T>
    where
        Self: GetScalar<T>,
        __optional_move_assign_base<T>: optional::New,
    {
        let v = <Self as GetScalar<T>>::get_scalar(self);
        if v.to_bool() {
            return optional_2::from_value(*v.deref_mut());
        }
        optional_2::<T>::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_tuple<T: Copy, const N: usize, U: Copy>(
        &self,
        ret: Ptr<optional::optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    ) where
        U: rt::Destroy,
        Ptr<U>: ApplyIndex<IRObjectToCorpusClosure_2<T>, N, (), (), ()>,
        Ptr<optional::optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>:
            Apply<IRObjectToCorpusClosure<T>, U, Ptr<U>, 0, 0>,
    {
        // Must be a tuple like object.
        let elems = self.subs();
        if !elems.to_bool_2() || elems.arrow_mut_2().size() != N {
            *ret.m() = optional::optional::from_nullopt_t(NULLOPT);
            return;
        }
        let mut it = elems.arrow_mut_2().begin();
        rt::object!(U, mut parts = <Ptr<U> as ApplyIndex<IRObjectToCorpusClosure_2<T>, N, (), (), ()>>::apply_index(IRObjectToCorpusClosure_2::<T> { it: it.p(), _of: PhantomData }));
        <Ptr<optional::optional<T, __optional_move_base<T, __optional_destruct_base<T>>>> as Apply<
            IRObjectToCorpusClosure<T>,
            U,
            Ptr<U>,
            0,
            0,
        >>::apply(ret, Ptr::to(&mut IRObjectToCorpusClosure::<T> { _empty: 0, _of: PhantomData }), parts.p());
    }

    #[inline]
    pub unsafe fn to_corpus_vector<T: Copy>(
        &self,
        ret: Ptr<
            optional::optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
    ) where
        vector<T, allocator<T>>: rt::Destroy + crate::lib::vector::Emplace<T, T>,
        Self: ToCorpus<T>,
    {
        let elems = self.subs();
        if !elems.to_bool_2() {
            *ret.m() = optional::optional::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(vector<T, allocator<T>>, out = vector::<T, allocator<T>>::new());
        let range = elems.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let inner = <Self as ToCorpus<T>>::to_corpus(&elem);
            if inner.to_bool() {
                out.insert(__wrap_iter::from_ptr(out.end_mut()), inner.deref_move());
            } else {
                *ret.m() = optional::optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        *ret.m() = optional::optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value(out.p());
    }

    #[inline]
    pub unsafe fn visit<F: Copy>(&self, visitor: Ptr<F>)
    where
        Ptr<F>: Visit,
    {
        <Ptr<F> as Visit>::visit(visitor, self.value.p());
    }

    #[inline]
    pub unsafe fn with_value_u8(v: u8) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    #[inline]
    pub unsafe fn with_value_u32(v: u32) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    #[inline]
    pub unsafe fn with_value_u16(v: u16) -> Self { Self { value: variant::from_arg_1::<_, usize>(v as usize) } }

    #[inline]
    pub unsafe fn with_f64(v: f64) -> Self { Self { value: variant::from_arg::<_, f64>(v) } }

    #[inline]
    pub unsafe fn construct(&self, v: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>) {
        self.value.construct_move(v);
    }

    /// Returns true if it has subs, false otherwise.
    #[inline]
    pub unsafe fn has_subs(&self) -> bool { holds_alternative::<_, 4>(self.value.p()) }

    #[inline]
    pub unsafe fn get_scalar_bool(&self) -> optional_2<bool> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i != 0) } else { optional_2::<bool>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_i8(&self) -> optional_2<i8> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i as i8) } else { optional_2::<i8>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_element_of_impl_corpus_type(&self) -> optional_2<usize> {
        let inner = self.get_scalar::<usize, 1>();
        if inner.to_bool() {
            optional_2::from_value(*inner.deref_mut())
        } else {
            optional_2::<usize>::from_nullopt_t(NULLOPT)
        }
    }

    #[inline]
    pub unsafe fn get_scalar_i32(&self) -> optional_2<i32> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i as i32) } else { optional_2::<i32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_string(&self) -> optional_3<string_view> {
        let out = optional_3::<string_view>::new();
        let s = get_if_2::<string, _, 3, Ptr<UnionStringBasicString>, _>(self.value.p());
        if !s.is_null() {
            out.assign_value_5(s);
        }
        out
    }

    #[inline]
    pub unsafe fn get_scalar_u8(&self) -> optional_2<u8> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i as u8) } else { optional_2::<u8>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u32(&self) -> optional_2<u32> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i as u32) } else { optional_2::<u32>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_u16(&self) -> optional_2<u16> {
        let i = get_if_2::<usize, _, 1, (), _>(self.value.p());
        if !i.is_null() { optional_2::from_value(*i as u16) } else { optional_2::<u16>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn get_scalar_flag(&self) -> optional_2<i32> {
        let inner = self.get_scalar_i32();
        if inner.to_bool() {
            optional_2::from_value(*inner.deref_mut())
        } else {
            optional_2::<i32>::from_nullopt_t(NULLOPT)
        }
    }

    /// If this node contains subs, return it as a Span. Otherwise, nullopt.
    #[inline]
    pub unsafe fn subs(&self) -> optional_3<Span<Self>> {
        let i = get_if_2::<vector<Self, allocator<Self>>, _, 4, (), _>(self.value.p());
        if !i.is_null() {
            return optional_3::<Span<Self>>::from_value_ir_object(i);
        }
        // The empty vector is serialized the same way as the monostate: nothing.
        // Handle that case too.
        if holds_alternative::<_, 0>(self.value.p()) {
            return optional_3::from_value(Span::<Self>::new());
        }
        optional_3::from_nullopt_t(NULLOPT)
    }

    /// Set this node to contain subs, and return a reference to the vector of
    /// them.
    /// Overwrites any existing data.
    #[inline]
    pub unsafe fn mutable_subs(&self) -> Ptr<vector<Self, allocator<Self>>> {
        if !holds_alternative::<_, 4>(self.value.p()) {
            self.value.emplace_ir_object();
        }
        get_mut_2::<vector<Self, allocator<Self>>, _, 4, ()>(self.value.p())
    }

    #[inline]
    pub unsafe fn from_corpus_string(ret: Ptr<Self>, value: Ptr<string>) {
        ret.construct(Ptr::to(&mut rt::scoped(variant::from_arg_3::<Ptr<string>>(value)).0));
    }

    #[inline]
    pub unsafe fn from_corpus_u8(ret: Ptr<Self>, value: Ptr<vector<u8, allocator<u8>>>) {
        ret.construct(Ptr::to(
            &mut rt::scoped(variant::from_arg_3::<string>(Ptr::to(
                &mut rt::scoped(string::with_value_and_n(
                    value.data().cast(),
                    value.size(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            )))
            .0,
        ));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FromCorpusClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl FromCorpusClosure<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<IRObject>,
        elem: Ptr<i32>,
        elem_2: Ptr<i32>,
        elem_3: Ptr<i32>,
        elem_4: Ptr<i32>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(4);
        {
            rt::object!(IRObject, t = IRObject::from_corpus::<i32>(*elem));
            v.push_back_move_2(t);
            rt::object!(IRObject, t_2 = IRObject::from_corpus::<i32>(*elem_2));
            v.push_back_move_2(t_2);
            rt::object!(IRObject, t_3 = IRObject::from_corpus::<i32>(*elem_3));
            v.push_back_move_2(t_3);
            rt::object!(IRObject, t_4 = IRObject::from_corpus::<i32>(*elem_4));
            v.push_back_move_2(t_4);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<IRObject>,
        elem: Ptr<u8>,
        elem_2: Ptr<u8>,
        elem_3: Ptr<u8>,
        elem_4: Ptr<u8>,
        elem_5: Ptr<u8>,
        elem_6: Ptr<u8>,
        elem_7: Ptr<u8>,
        elem_8: Ptr<u8>,
        elem_9: Ptr<u8>,
        elem_10: Ptr<u8>,
        elem_11: Ptr<u8>,
        elem_12: Ptr<u8>,
        elem_13: Ptr<u8>,
        elem_14: Ptr<u8>,
        elem_15: Ptr<u8>,
        elem_16: Ptr<u8>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(16);
        {
            rt::object!(IRObject, t = IRObject::from_corpus::<u8>(*elem));
            v.push_back_move_2(t);
            rt::object!(IRObject, t_2 = IRObject::from_corpus::<u8>(*elem_2));
            v.push_back_move_2(t_2);
            rt::object!(IRObject, t_3 = IRObject::from_corpus::<u8>(*elem_3));
            v.push_back_move_2(t_3);
            rt::object!(IRObject, t_4 = IRObject::from_corpus::<u8>(*elem_4));
            v.push_back_move_2(t_4);
            rt::object!(IRObject, t_5 = IRObject::from_corpus::<u8>(*elem_5));
            v.push_back_move_2(t_5);
            rt::object!(IRObject, t_6 = IRObject::from_corpus::<u8>(*elem_6));
            v.push_back_move_2(t_6);
            rt::object!(IRObject, t_7 = IRObject::from_corpus::<u8>(*elem_7));
            v.push_back_move_2(t_7);
            rt::object!(IRObject, t_8 = IRObject::from_corpus::<u8>(*elem_8));
            v.push_back_move_2(t_8);
            rt::object!(IRObject, t_9 = IRObject::from_corpus::<u8>(*elem_9));
            v.push_back_move_2(t_9);
            rt::object!(IRObject, t_10 = IRObject::from_corpus::<u8>(*elem_10));
            v.push_back_move_2(t_10);
            rt::object!(IRObject, t_11 = IRObject::from_corpus::<u8>(*elem_11));
            v.push_back_move_2(t_11);
            rt::object!(IRObject, t_12 = IRObject::from_corpus::<u8>(*elem_12));
            v.push_back_move_2(t_12);
            rt::object!(IRObject, t_13 = IRObject::from_corpus::<u8>(*elem_13));
            v.push_back_move_2(t_13);
            rt::object!(IRObject, t_14 = IRObject::from_corpus::<u8>(*elem_14));
            v.push_back_move_2(t_14);
            rt::object!(IRObject, t_15 = IRObject::from_corpus::<u8>(*elem_15));
            v.push_back_move_2(t_15);
            rt::object!(IRObject, t_16 = IRObject::from_corpus::<u8>(*elem_16));
            v.push_back_move_2(t_16);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<IRObject>,
        elem: Ptr<i32>,
        elem_2: Ptr<i32>,
        elem_3: Ptr<vector<u8, allocator<u8>>>,
        elem_4: Ptr<bool>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(4);
        {
            rt::object!(IRObject, t = IRObject::from_corpus::<i32>(*elem));
            v.push_back_move_2(t);
            rt::object!(IRObject, t_2 = IRObject::from_corpus::<i32>(*elem_2));
            v.push_back_move_2(t_2);
            rt::object!(t_3 = IRObject::from_corpus_u8(elem_3));
            v.push_back_move_2(t_3);
            rt::object!(IRObject, t_4 = IRObject::from_corpus::<bool>(*elem_4));
            v.push_back_move_2(t_4);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<IRObject>,
        elem: Ptr<i32>,
        elem_2: Ptr<i32>,
        elem_3: Ptr<vector<u8, allocator<u8>>>,
    ) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(3);
        {
            rt::object!(IRObject, t = IRObject::from_corpus::<i32>(*elem));
            v.push_back_move_2(t);
            rt::object!(IRObject, t_2 = IRObject::from_corpus::<i32>(*elem_2));
            v.push_back_move_2(t_2);
            rt::object!(t_3 = IRObject::from_corpus_u8(elem_3));
            v.push_back_move_2(t_3);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<tuple_1_2> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<i32>) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(1);
        {
            rt::object!(IRObject, t = IRObject::from_corpus::<i32>(*elem));
            v.push_back_move_2(t);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<string>, elem_2: Ptr<string>) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(2);
        {
            rt::object!(t = IRObject::from_corpus_string(elem));
            v.push_back_move_2(t);
            rt::object!(t_2 = IRObject::from_corpus_string(elem_2));
            v.push_back_move_2(t_2);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<string>) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(1);
        {
            rt::object!(t = IRObject::from_corpus_string(elem));
            v.push_back_move_2(t);
        }
        ret.construct_move(obj.p());
    }
}

impl FromCorpusClosure<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<IRObject>, elem: Ptr<vector<i32, allocator<i32>>>, elem_2: Ptr<i32>) {
        rt::scoped!(IRObject, obj = IRObject::new());
        let v = obj.mutable_subs();
        v.reserve_2(2);
        {
            rt::object!(IRObject, t = IRObject::from_corpus_vector::<i32>(elem));
            v.push_back_move_2(t);
            rt::object!(IRObject, t_2 = IRObject::from_corpus::<i32>(*elem_2));
            v.push_back_move_2(t_2);
        }
        ret.construct_move(obj.p());
    }
}

impl IRObject {
    #[inline]
    pub unsafe fn to_corpus_element_of_impl_corpus_type(&self) -> optional_2<usize> {
        let v = self.get_scalar_element_of_impl_corpus_type();
        if v.to_bool() {
            return optional_2::from_value(*v.deref_mut());
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_i32(&self) -> optional_2<i32> {
        let v = self.get_scalar_i32();
        if v.to_bool() {
            return optional_2::from_value(*v.deref_mut());
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn to_corpus_i32_array(&self) -> optional_3<array<i32, 4>> {
        // Must be a tuple like object.
        let elems = self.subs();
        if !elems.to_bool_2() || elems.arrow_mut_2().size() != 4 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let mut it = elems.arrow_mut_2().begin();
        let mut parts = apply_index_4_3::<_, TupleI32OptionalI32Optional>(IRObjectToCorpusClosure_2::<array<i32, 4>> {
            it: it.p(),
            _of: PhantomData,
        });
        apply_6::<_, _, Ptr<IRObjectToCorpusClosure<array<i32, 4>>>, _, _, _, _>(
            Ptr::to(&mut IRObjectToCorpusClosure::<array<i32, 4>> { _empty: 0, _of: PhantomData }),
            parts.p(),
        )
    }

    #[inline]
    pub unsafe fn to_corpus_u8_array(&self) -> optional_3<array<u8, 16>> {
        // Must be a tuple like object.
        let elems = self.subs();
        if !elems.to_bool_2() || elems.arrow_mut_2().size() != 16 {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let mut it = elems.arrow_mut_2().begin();
        let mut parts = apply_index_16_3(IRObjectToCorpusClosure_2::<array<u8, 16>> { it: it.p(), _of: PhantomData });
        apply_move_tuple_ref(
            Ptr::to(&mut IRObjectToCorpusClosure::<array<u8, 16>> { _empty: 0, _of: PhantomData }),
            parts.p(),
        )
    }

    #[inline]
    pub unsafe fn to_corpus_string(&self, ret: Ptr<OptionalStringBasicString>) {
        let v = self.get_scalar_string();
        if v.to_bool_2() {
            *ret.m() = {
                OptionalStringBasicString::from_value(Ptr::to(
                    &mut rt::scoped(string::with_string_view(*v.deref_mut(), rt::zeroed!(allocator<i8>))).0,
                ))
            };
            return;
        }
        *ret.m() = OptionalStringBasicString::from_nullopt_t(NULLOPT);
    }

    #[inline]
    pub unsafe fn to_corpus_i32_tuple(&self) -> OptionalI32Tuple {
        // Must be a tuple like object.
        let elems = self.subs();
        if !elems.to_bool_2() || elems.arrow_mut_2().size() != 1 {
            return OptionalI32Tuple::from_nullopt_t(NULLOPT);
        }
        let mut it = elems.arrow_mut_2().begin();
        let mut parts = apply_index_1::<_, TupleOptional_2<optional_2<i32>>>(IRObjectToCorpusClosure_2::<tuple_1_2> {
            it: it.p(),
            _of: PhantomData,
        });
        apply::<_, _, _, _, optional_2<i32>, (), _>(
            Ptr::to(&mut IRObjectToCorpusClosure::<tuple_1_2> { _empty: 0, _of: PhantomData }),
            parts.p(),
        )
    }

    #[inline]
    pub unsafe fn to_corpus_u8_vector(&self, ret: Ptr<OptionalU8Vector>) {
        let v = get_if_2::<string, _, 3, Ptr<UnionStringBasicString>, _>(self.value.p());
        if !v.is_null() {
            rt::scoped!(vector<u8, allocator<u8>>, out = vector::<u8, allocator<u8>>::new());
            out.resize(v.size());
            if !v.empty() {
                rt::memcpy(out.data_mut().cast::<rt::c_void>(), v.data().cast::<rt::c_void>(), v.size());
            }
            *ret.m() = OptionalU8Vector::from_value(out.p());
            return;
        }
        let elems = self.subs();
        if !elems.to_bool_2() {
            *ret.m() = OptionalU8Vector::from_nullopt_t(NULLOPT);
            return;
        }
        rt::scoped!(vector<u8, allocator<u8>>, out = vector::<u8, allocator<u8>>::new());
        let range = elems.deref_mut();
        for elem in rt::each(range.begin(), range.end()) {
            let inner = elem.to_corpus::<u8>();
            if inner.to_bool() {
                out.insert(__wrap_iter::from_ptr(out.end_mut()), inner.deref_move());
            } else {
                *ret.m() = OptionalU8Vector::from_nullopt_t(NULLOPT);
                return;
            }
        }
        *ret.m() = OptionalU8Vector::from_value(out.p());
    }

    #[inline]
    pub unsafe fn to_corpus_flag(&self) -> optional_2<i32> {
        let v = self.get_scalar_flag();
        if v.to_bool() {
            return optional_2::from_value(*v.deref_mut());
        }
        optional_2::from_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectToCorpusClosure_2<T> {
    pub it: Ptr<Ptr<IRObject>>,
    pub _of: PhantomData<T>,
}

impl IRObjectToCorpusClosure_2<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        &self,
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
    ) -> tuple_16<optional_2<u8>> {
        let v = *self.it;
        *self.it.m() = v.add(1);
        tuple_16::<optional_2<u8>>::with_16_values_and_value(
            v.to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus::<u8>(),
        )
    }
}

impl IRObjectToCorpusClosure_2<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        &self,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) -> TupleI32OptionalI32Optional {
        let v = *self.it;
        *self.it.m() = v.add(1);
        TupleI32OptionalI32Optional::with_4_values_0(
            v.to_corpus_i32(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus_i32(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus_i32(),
            ({
                let v_2 = *self.it;
                *self.it.m() = v_2.add(1);
                v_2
            })
            .to_corpus_i32(),
        )
    }
}

impl IRObjectToCorpusClosure_2<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleI32OptionalBool>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
        i_4: integral_constant<usize>,
    ) {
        rt::temp!(t, OptionalU8Vector);
        ret.construct(
            ({
                let v = *self.it;
                *self.it.m() = v.add(1);
                v
            })
            .to_corpus_i32(),
            ({
                let v = *self.it;
                *self.it.m() = v.add(1);
                v
            })
            .to_corpus_i32(),
            {
                let v = *self.it;
                *self.it.m() = v.add(1);
                v.to_corpus_u8_vector(t.p());
                t.live()
            },
            Ptr::to(
                &mut ({
                    let v = *self.it;
                    *self.it.m() = v.add(1);
                    v
                })
                .to_corpus::<bool>(),
            ),
        );
    }
}

impl IRObjectToCorpusClosure_2<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleI32OptionalI32>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
        i_3: integral_constant<usize>,
    ) {
        rt::temp!(t, OptionalU8Vector);
        ret.construct_with_3_values::<optional_2<i32>, _, _>(
            ({
                let v = *self.it;
                *self.it.m() = v.add(1);
                v
            })
            .to_corpus_i32(),
            ({
                let v = *self.it;
                *self.it.m() = v.add(1);
                v
            })
            .to_corpus_i32(),
            {
                let v = *self.it;
                *self.it.m() = v.add(1);
                v.to_corpus_u8_vector(t.p());
                t.live()
            },
        );
    }
}

impl IRObjectToCorpusClosure_2<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>>>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let v = *self.it;
        *self.it.m() = v.add(1);
        rt::object!(OptionalI32Vector, t = v.to_corpus_vector::<i32>());
        ret.construct(
            t,
            Ptr::to(
                &mut ({
                    let v_2 = *self.it;
                    *self.it.m() = v_2.add(1);
                    v_2
                })
                .to_corpus_i32(),
            ),
        );
    }
}

impl IRObjectToCorpusClosure_2<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>>,
        i: integral_constant<usize>,
        i_2: integral_constant<usize>,
    ) {
        let v = *self.it;
        *self.it.m() = v.add(1);
        rt::object!(OptionalStringBasicString, t = v.to_corpus_string());
        let v_2 = *self.it;
        *self.it.m() = v_2.add(1);
        rt::object!(OptionalStringBasicString, t_2 = v_2.to_corpus_string());
        ret.construct(t, t_2);
    }
}

impl IRObjectToCorpusClosure_2<tuple_1_2> {
    #[inline]
    pub unsafe fn call(&self, i: integral_constant<usize>) -> TupleOptional_2<optional_2<i32>> {
        let v = *self.it;
        *self.it.m() = v.add(1);
        TupleOptional_2::from_optional(v.to_corpus_i32())
    }
}

impl IRObjectToCorpusClosure_2<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<TupleOptional<OptionalStringBasicString>>, i: integral_constant<usize>) {
        let v = *self.it;
        *self.it.m() = v.add(1);
        rt::object!(OptionalStringBasicString, t = v.to_corpus_string());
        ret.construct(t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IRObjectToCorpusClosure<T> {
    pub _empty: u8,
    pub _of: PhantomData<T>,
}

impl IRObjectToCorpusClosure<array<i32, 4>> {
    #[inline]
    pub unsafe fn call(
        &self,
        part: Ptr<optional_2<i32>>,
        part_2: Ptr<optional_2<i32>>,
        part_3: Ptr<optional_2<i32>>,
        part_4: Ptr<optional_2<i32>>,
    ) -> optional_3<array<i32, 4>> {
        if !part.to_bool() || (!part_2.to_bool() || (!part_3.to_bool() || !part_4.to_bool())) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(array::<i32, 4> {
            __elems: [*(*part).deref_move(), *(*part_2).deref_move(), *(*part_3).deref_move(), *(*part_4).deref_move()],
        })
    }
}

impl IRObjectToCorpusClosure<TupleI32I32U8Allocator> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalI32TupleBool>,
        part: Ptr<optional_2<i32>>,
        part_2: Ptr<optional_2<i32>>,
        part_3: Ptr<OptionalU8Vector>,
        part_4: Ptr<optional_2<bool>>,
    ) {
        if !part.to_bool() || (!part_2.to_bool() || (!part_3.to_bool() || !part_4.to_bool())) {
            *ret.m() = OptionalI32TupleBool::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = {
            OptionalI32TupleBool::from_value_tuple(Ptr::to(
                &mut rt::scoped(TupleI32I32U8Allocator::with_4_values_0_i32(
                    *(*part).deref_move(),
                    *(*part_2).deref_move(),
                    (*part_3).deref_move(),
                    (*part_4).deref_move(),
                ))
                .0,
            ))
        };
    }
}

impl IRObjectToCorpusClosure<TupleI32I32U8> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalI32TupleU8>,
        part: Ptr<optional_2<i32>>,
        part_2: Ptr<optional_2<i32>>,
        part_3: Ptr<OptionalU8Vector>,
    ) {
        if !part.to_bool() || (!part_2.to_bool() || !part_3.to_bool()) {
            *ret.m() = OptionalI32TupleU8::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = {
            OptionalI32TupleU8::from_value(Ptr::to(
                &mut rt::scoped(TupleI32I32U8::with_3_values_0_i32(
                    *(*part).deref_move(),
                    *(*part_2).deref_move(),
                    (*part_3).deref_move(),
                ))
                .0,
            ))
        };
    }
}

impl IRObjectToCorpusClosure<tuple_1_2> {
    #[inline]
    pub unsafe fn call(&self, part: Ptr<optional_2<i32>>) -> OptionalI32Tuple {
        if !part.to_bool() {
            return OptionalI32Tuple::from_nullopt_t(NULLOPT);
        }
        OptionalI32Tuple::from_value(tuple_1_2::new_2(*(*part).deref_move()))
    }
}

impl IRObjectToCorpusClosure<TupleStringBasicStringString> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalStringTupleString>,
        part: Ptr<OptionalStringBasicString>,
        part_2: Ptr<OptionalStringBasicString>,
    ) {
        if !part.to_bool() || !part_2.to_bool() {
            *ret.m() = OptionalStringTupleString::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = {
            OptionalStringTupleString::from_value_string(Ptr::to(
                &mut rt::scoped(TupleStringBasicStringString::new((*part).deref_move(), (*part_2).deref_move())).0,
            ))
        };
    }
}

impl IRObjectToCorpusClosure<TupleStringBasicStringI8> {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<OptionalStringTupleI8>, part: Ptr<OptionalStringBasicString>) {
        if !part.to_bool() {
            *ret.m() = OptionalStringTupleI8::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = {
            OptionalStringTupleI8::from_value_string(Ptr::to(
                &mut rt::scoped(TupleStringBasicStringI8::new((*part).deref_move())).0,
            ))
        };
    }
}

impl IRObjectToCorpusClosure<TupleI32VectorI32> {
    #[inline]
    pub unsafe fn call(
        &self,
        ret: Ptr<OptionalI32VectorTuple>,
        part: Ptr<OptionalI32Vector>,
        part_2: Ptr<optional_2<i32>>,
    ) {
        if !part.to_bool() || !part_2.to_bool() {
            *ret.m() = OptionalI32VectorTuple::from_nullopt_t(NULLOPT);
            return;
        }
        *ret.m() = {
            OptionalI32VectorTuple::from_value_i32(Ptr::to(
                &mut rt::scoped(TupleI32VectorI32::new((*part).deref_move(), (*part_2).deref_move())).0,
            ))
        };
    }
}

impl IRObjectToCorpusClosure<array<u8, 16>> {
    #[inline]
    pub unsafe fn call(
        &self,
        part: Ptr<optional_2<u8>>,
        part_2: Ptr<optional_2<u8>>,
        part_3: Ptr<optional_2<u8>>,
        part_4: Ptr<optional_2<u8>>,
        part_5: Ptr<optional_2<u8>>,
        part_6: Ptr<optional_2<u8>>,
        part_7: Ptr<optional_2<u8>>,
        part_8: Ptr<optional_2<u8>>,
        part_9: Ptr<optional_2<u8>>,
        part_10: Ptr<optional_2<u8>>,
        part_11: Ptr<optional_2<u8>>,
        part_12: Ptr<optional_2<u8>>,
        part_13: Ptr<optional_2<u8>>,
        part_14: Ptr<optional_2<u8>>,
        part_15: Ptr<optional_2<u8>>,
        part_16: Ptr<optional_2<u8>>,
    ) -> optional_3<array<u8, 16>> {
        if !part.to_bool()
            || (!part_2.to_bool()
                || (!part_3.to_bool()
                    || (!part_4.to_bool()
                        || (!part_5.to_bool()
                            || (!part_6.to_bool()
                                || (!part_7.to_bool()
                                    || (!part_8.to_bool()
                                        || (!part_9.to_bool()
                                            || (!part_10.to_bool()
                                                || (!part_11.to_bool()
                                                    || (!part_12.to_bool()
                                                        || (!part_13.to_bool()
                                                            || (!part_14.to_bool()
                                                                || (!part_15.to_bool()
                                                                    || !part_16.to_bool()))))))))))))))
        {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(array::<u8, 16> {
            __elems: [
                *(*part).deref_move(),
                *(*part_2).deref_move(),
                *(*part_3).deref_move(),
                *(*part_4).deref_move(),
                *(*part_5).deref_move(),
                *(*part_6).deref_move(),
                *(*part_7).deref_move(),
                *(*part_8).deref_move(),
                *(*part_9).deref_move(),
                *(*part_10).deref_move(),
                *(*part_11).deref_move(),
                *(*part_12).deref_move(),
                *(*part_13).deref_move(),
                *(*part_14).deref_move(),
                *(*part_15).deref_move(),
                *(*part_16).deref_move(),
            ],
        })
    }
}

impl rt::Destroy for IRObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut IRObject) { IRObject::destroy(&*this) }
}

rt::forward!(IRObject as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(IRObject as New<bool>: new(v: bool) -> Self = Self::with_value_bool);
rt::forward!(IRObject as New<i8>: new(v: i8) -> Self = Self::with_value_i8);

impl New<usize> for IRObject {
    #[inline(always)]
    unsafe fn new(v: usize) -> Self { IRObject::with_value(v) }
}

impl New<i32> for IRObject {
    #[inline(always)]
    unsafe fn new(v: i32) -> Self { IRObject::with_value_2(v) }
}

rt::forward!(IRObject as New<u8>: new(v: u8) -> Self = Self::with_value_u8);
rt::forward!(IRObject as New<u32>: new(v: u32) -> Self = Self::with_value_u32);
rt::forward!(IRObject as New<u16>: new(v: u16) -> Self = Self::with_value_u16);
rt::forward!(IRObject as New<f64>: new(v: f64) -> Self = Self::with_f64);
rt::forward!(IRObject as GetScalar<bool>: get_scalar(&self) -> optional_2<bool> = Self::get_scalar_bool);
rt::forward!(IRObject as GetScalar<i8>: get_scalar(&self) -> optional_2<i8> = Self::get_scalar_i8);
rt::forward!(IRObject as GetScalar<f64>: get_scalar(&self) -> optional_2<f64> = Self::get_scalar::<f64, 2>);
rt::forward!(IRObject as GetScalar<usize>: get_scalar(&self) -> optional_2<usize> = Self::get_scalar::<usize, 1>);
rt::forward!(IRObject as GetScalar<u8>: get_scalar(&self) -> optional_2<u8> = Self::get_scalar_u8);
rt::forward!(IRObject as GetScalar<u32>: get_scalar(&self) -> optional_2<u32> = Self::get_scalar_u32);
rt::forward!(IRObject as GetScalar<u16>: get_scalar(&self) -> optional_2<u16> = Self::get_scalar_u16);

pub trait Emplace<_Tp, const IP: usize>: Sized {
    unsafe fn emplace(&self) -> Ptr<_Tp>;
}

pub trait New<T>: Sized {
    unsafe fn new(v: T) -> IRObject;
}

pub trait Apply<_Fn, T, _Tuple, const N: usize, const M: usize>: Sized {
    unsafe fn apply(ret: Self, __f: Ptr<_Fn>, __t: _Tuple);
}

rt::forward!(IRObject as FromCorpus<string>: from_corpus(ret: Ptr<IRObject>, value: Ptr<string>) = Self::from_corpus_string);
rt::forward!(IRObject as FromCorpus<vector<i32, allocator<i32>>>: from_corpus(ret: Ptr<IRObject>, value: Ptr<vector<i32, allocator<i32>>>) = Self::from_corpus_vector::<i32>);
rt::forward!(IRObject as FromCorpus<vector<u16, allocator<u16>>>: from_corpus(ret: Ptr<IRObject>, value: Ptr<vector<u16, allocator<u16>>>) = Self::from_corpus_vector::<u16>);
rt::forward!(IRObject as FromCorpus<vector<u8, allocator<u8>>>: from_corpus(ret: Ptr<IRObject>, value: Ptr<vector<u8, allocator<u8>>>) = Self::from_corpus_u8);
rt::forward!(FromCorpusClosure<array<i32, 4>> as CallWith4Elem<i32, i32>: call(&self, ret: Ptr<IRObject>, elem: Ptr<i32>, elem_2: Ptr<i32>, elem_3: Ptr<i32>, elem_4: Ptr<i32>) = Self::call);
rt::forward!(FromCorpusClosure<TupleI32I32U8Allocator> as CallWith4Elem<vector<u8, allocator<u8>>, bool>: call(&self, ret: Ptr<IRObject>, elem: Ptr<i32>, elem_2: Ptr<i32>, elem_3: Ptr<vector<u8, allocator<u8>>>, elem_4: Ptr<bool>) = Self::call);
rt::forward!(FromCorpusClosure<tuple_1_2> as CallWithElem<i32>: call(&self, ret: Ptr<IRObject>, elem: Ptr<i32>) = Self::call);
rt::forward!(FromCorpusClosure<TupleStringBasicStringString> as CallWith2Elem<string, string>: call(&self, ret: Ptr<IRObject>, elem: Ptr<string>, elem_2: Ptr<string>) = Self::call);
rt::forward!(FromCorpusClosure<TupleStringBasicStringI8> as CallWithElem<string>: call(&self, ret: Ptr<IRObject>, elem: Ptr<string>) = Self::call);
rt::forward!(FromCorpusClosure<TupleI32VectorI32> as CallWith2Elem<vector<i32, allocator<i32>>, i32>: call(&self, ret: Ptr<IRObject>, elem: Ptr<vector<i32, allocator<i32>>>, elem_2: Ptr<i32>) = Self::call);

pub trait GetScalar<T>: Sized {
    unsafe fn get_scalar(&self) -> optional_2<T>;
}

rt::forward!(IRObject as ToCorpus<bool>: to_corpus(&self) -> optional_2<bool> = Self::to_corpus::<bool>);
rt::forward!(IRObject as ToCorpus<i8>: to_corpus(&self) -> optional_2<i8> = Self::to_corpus::<i8>);
rt::forward!(IRObject as ToCorpus<f64>: to_corpus(&self) -> optional_2<f64> = Self::to_corpus::<f64>);
rt::forward!(IRObject as ToCorpus<u8>: to_corpus(&self) -> optional_2<u8> = Self::to_corpus::<u8>);
rt::forward!(IRObject as ToCorpus<u32>: to_corpus(&self) -> optional_2<u32> = Self::to_corpus::<u32>);
rt::forward!(IRObject as ToCorpus<usize>: to_corpus(&self) -> optional_2<usize> = Self::to_corpus::<usize>);
rt::forward!(IRObject as ToCorpus<u16>: to_corpus(&self) -> optional_2<u16> = Self::to_corpus::<u16>);
rt::forward!(IRObject as ToCorpus<i32>: to_corpus(&self) -> optional_2<i32> = Self::to_corpus_i32);
rt::forward!(IRObject as container_of_impl::ToCorpus<string>: to_corpus(&self, ret: Ptr<OptionalStringBasicString>) = Self::to_corpus_string);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<i32, allocator<i32>>>: to_corpus(&self, ret: Ptr<OptionalI32Vector>) = Self::to_corpus_vector::<i32>);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<u16, allocator<u16>>>: to_corpus(&self, ret: Ptr<OptionalU16>) = Self::to_corpus_vector::<u16>);
rt::forward!(IRObject as container_of_impl::ToCorpus<vector<u8, allocator<u8>>>: to_corpus(&self, ret: Ptr<OptionalU8Vector>) = Self::to_corpus_u8_vector);
rt::forward!(IRObjectToCorpusClosure_2<TupleI32VectorI32> as CallWithUsize_11<TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>>>: call(&self, ret: Ptr<TupleOptionalOptional_2<OptionalI32Vector, optional_2<i32>>>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
rt::forward!(IRObjectToCorpusClosure_2<TupleStringBasicStringString> as CallWithUsize_11<TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>>: call(&self, ret: Ptr<TupleOptionalOptional<OptionalStringBasicString, OptionalStringBasicString>>, i: integral_constant<usize>, i_2: integral_constant<usize>) = Self::call);
rt::forward!(IRObjectToCorpusClosure<TupleStringBasicStringString> as CallWith2Part<TupleStringBasicStringString, string, OptionalStringBasicString, OptionalStringBasicString>: call(&self, ret: Ptr<OptionalStringTupleString>, part: Ptr<OptionalStringBasicString>, part_2: Ptr<OptionalStringBasicString>) = Self::call);
rt::forward!(IRObjectToCorpusClosure<TupleI32VectorI32> as CallWith2Part<TupleI32VectorI32, vector<i32, allocator<i32>>, optional_2<i32>, OptionalI32Vector>: call(&self, ret: Ptr<OptionalI32VectorTuple>, part: Ptr<OptionalI32Vector>, part_2: Ptr<optional_2<i32>>) = Self::call);

pub trait Visit: Sized {
    unsafe fn visit(
        __visitor: Self,
        __vs: Ptr<variant<TraitsF64, __copy_constructor<TraitsF64, UnionMonostateAvailable>>>,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OutputVisitor {
    pub indent: i32,
    pub out: Ptr<string>,
}

impl OutputVisitor {
    #[inline]
    pub unsafe fn call(&self, value: usize) {
        rt::local!(t, AlphaNum);
        str_append_with_alpha_num(
            self.out.raw(),
            Ptr::to(&mut AlphaNum::new(c"i: ".p())).raw(),
            ({
                t.construct_from_usize(value);
                t
            })
            .raw(),
        );
    }

    #[inline]
    pub unsafe fn call_f64(&self, value: f64) {
        // Print with the maximum precision necessary to prevent losses.
        str_append_format_f64(
            self.out,
            Ptr::to(&mut FormatSpecTemplate2::<655355, 0x9fe00>::new(c"d: %.*g".p())),
            MAX_DIGITS10_F64_STATIC.p(),
            value.p(),
        );
    }

    #[inline]
    pub unsafe fn call_string(&self, value: Ptr<string>) {
        str_append(self.out.raw(), Ptr::to(&mut AlphaNum::new(c"s: \"".p())).raw());
        for c in rt::values(value.begin().__i, value.end().__i) {
            if isprint(c as i32) != 0 && c != 92 && c as u8 != b'"' {
                self.out.append_usize(1, c);
            } else {
                str_append_format(self.out, Ptr::to(&mut FormatSpecTemplate::<0x1fffb>::new(c"\\%03o".p())), c.p());
            }
        }
        str_append(self.out.raw(), Ptr::to(&mut AlphaNum::new(c"\"".p())).raw());
    }

    #[inline]
    pub unsafe fn call_ir_object(&self, value: Ptr<vector<IRObject, allocator<IRObject>>>) {
        for sub in rt::each(value.begin().__i, value.end().__i) {
            let has_subs = sub.has_subs();
            str_append_format_i8(
                self.out,
                Ptr::to(&mut FormatSpecTemplate3::<655355, 262148, 262148>::new(c"%*ssub {%s".p())),
                self.indent.p(),
                Ptr::new(rt::EMPTY.as_ptr() as *mut [i8; 1]),
                if has_subs { Ptr::new(rt::literal(b"\n\0")) } else { Ptr::new(rt::literal(b" \0")) },
            );
            sub.visit(Ptr::to(&mut Self { indent: self.indent.wrapping_add(2), out: self.out }));
            str_append_format_str(
                self.out,
                Ptr::to(&mut FormatSpecTemplate2::<655355, 262148>::new(c"%*s}\n".p())),
                Ptr::to(&mut if has_subs { self.indent } else { 0 }),
                if has_subs { Ptr::new(rt::EMPTY.as_ptr()) } else { c" ".p() },
            );
        }
    }
}

rt::forward!(OutputVisitor as CallWithValueIrObject<usize>: call(&self, value: usize) = Self::call);
rt::forward!(OutputVisitor as CallWithValueIrObject<f64>: call(&self, value: f64) = Self::call_f64);
rt::forward!(OutputVisitor as CallWithValueIrObject<Ptr<string>>: call(&self, value: Ptr<string>) = Self::call_string);
rt::forward!(OutputVisitor as CallWithValueIrObject<Ptr<vector<IRObject, allocator<IRObject>>>>: call(&self, value: Ptr<vector<IRObject, allocator<IRObject>>>) = Self::call_ir_object);

pub static HEADER: rt::Const<string_view> = rt::Const::new(string_view::of(c"FUZZTESTv1"));

pub unsafe fn read_token(in_: Ptr<string_view>) -> string_view {
    while !in_.empty() && isspace(*in_.index(0) as i32) != 0 {
        in_.remove_prefix(1);
    }
    if in_.empty() {
        return *in_;
    }
    let mut end: usize = 1;
    let is_literal = |c: i8| isalnum(c as i32) != 0 || c as u8 == b'+' || c as u8 == b'-' || c as u8 == b'.';
    if is_literal(*in_.index(0)) {
        while end < in_.size() && is_literal(*in_.index(end)) {
            end += 1;
        }
    } else if *in_.index(0) as u8 == b'"' {
        while end < in_.size() && *in_.index(end) as u8 != b'"' {
            end += 1;
        }
        if end < in_.size() {
            end += 1;
        }
    }
    let res = in_.substr_i8(0, end);
    in_.remove_prefix(end);
    res
}

pub unsafe fn read_scalar(out: Ptr<usize>, value: string_view) -> bool { simple_atoi(value, out) }

pub unsafe fn read_scalar_f64(out: Ptr<f64>, value: string_view) -> bool {
    simple_atod(rt::same_bytes(value), out.raw())
}

pub unsafe fn read_scalar_string(out: Ptr<string>, value: string_view) -> bool {
    if value.empty() || *value.index(0) as u8 != b'"' {
        return false;
    }
    value.remove_prefix(1);
    if value.empty() || *value.back() as u8 != b'"' {
        return false;
    }
    value.remove_suffix(1);
    while !value.empty() {
        if *value.index(0) != 92 {
            out.add_assign_i8(*value.index(0));
            value.remove_prefix(1);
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
            out.add_assign_i8(v as i8);
            value.remove_prefix(4);
        }
    }
    true
}

pub const MAX_PARSE_RECURSION_DEPTH: i32 = 128;

pub unsafe fn parse_impl(obj: Ptr<IRObject>, str_: Ptr<string_view>, recursion_depth: i32) -> bool {
    if recursion_depth > MAX_PARSE_RECURSION_DEPTH {
        return false;
    }
    let mut key = read_token(str_);
    if key.empty() || eq(key, string_view::of(c"}")) {
        // The object is empty. Put the token back and return.
        *str_.m() =
            string_view::with_value(key.data(), rt::ptr_diff(str_.data().add(str_.size()), key.data()) as usize);
        return true;
    }
    if eq(key, string_view::of(c"sub")) {
        let v = obj.mutable_subs();
        loop {
            if !eq(read_token(str_), string_view::of(c"{")) {
                return false;
            }
            if !parse_impl(v.emplace_back_2(), str_, recursion_depth + 1) {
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
        *str_.m() =
            string_view::with_value(key.data(), rt::ptr_diff(str_.data().add(str_.size()), key.data()) as usize);
        true
    } else {
        if !eq(read_token(str_), string_view::of(c":")) {
            return false;
        }
        let value = read_token(str_);
        if eq(key, string_view::of(c"i")) {
            read_scalar(obj.mutable_scalar::<usize, _, ()>(), value)
        } else if eq(key, string_view::of(c"d")) {
            read_scalar_f64(obj.mutable_scalar::<f64, _, ()>(), value)
        } else if eq(key, string_view::of(c"s")) {
            read_scalar_string(obj.mutable_scalar::<string, 3, Ptr<UnionStringBasicString>>(), value)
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
    pub buf: Ptr<i8>,
    pub offset: Ptr<usize>,
}

impl BinaryOutputVisitor {
    #[inline]
    pub unsafe fn call(&self, p1: monostate) {
        if !self.buf.is_null() {
            *self.buf.add(*self.offset).m() = BinaryFormatHeader::Empty as i8;
        }
        *self.offset.m() = (*self.offset).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn call_usize(&self, value: usize) {
        if !self.buf.is_null() {
            *self.buf.add(*self.offset).m() = BinaryFormatHeader::UInt64 as i8;
            self.buf.add(*self.offset).add(1).cast::<usize>().write_unaligned(value);
        }
        *self.offset.m() = (*self.offset).wrapping_add(1 + size_of::<usize>());
    }

    #[inline]
    pub unsafe fn call_f64(&self, value: f64) {
        if !self.buf.is_null() {
            *self.buf.add(*self.offset).m() = BinaryFormatHeader::Double as i8;
            self.buf.add(*self.offset).add(1).cast::<f64>().write_unaligned(value);
        }
        *self.offset.m() = (*self.offset).wrapping_add(1 + size_of::<f64>());
    }

    #[inline]
    pub unsafe fn call_string(&self, value: Ptr<string>) {
        let size = value.size();
        if !self.buf.is_null() {
            *self.buf.add(*self.offset).m() = BinaryFormatHeader::String as i8;
            self.buf.add(*self.offset).add(1).cast::<usize>().write_unaligned(size);
            rt::memcpy(
                self.buf.add(*self.offset).add(1).add(size_of::<usize>()).cast::<rt::c_void>(),
                value.data().cast::<rt::c_void>(),
                size,
            );
        }
        *self.offset.m() = (*self.offset).wrapping_add((1 + size_of::<usize>()).wrapping_add(size));
    }

    #[inline]
    pub unsafe fn call_ir_object(&self, value: Ptr<vector<IRObject, allocator<IRObject>>>) {
        let size = value.size();
        if !self.buf.is_null() {
            *self.buf.add(*self.offset).m() = BinaryFormatHeader::Object as i8;
            self.buf.add(*self.offset).add(1).cast::<usize>().write_unaligned(size);
        }
        *self.offset.m() = (*self.offset).wrapping_add(1 + size_of::<usize>());
        for sub in rt::each(value.begin().__i, value.end().__i) {
            sub.visit(Ptr::to(&mut Self { buf: self.buf, offset: self.offset }));
        }
    }
}

rt::forward!(BinaryOutputVisitor as CallWithValue<monostate>: call(&self, p1: monostate) = Self::call);
rt::forward!(BinaryOutputVisitor as CallWithValue<usize>: call(&self, value: usize) = Self::call_usize);
rt::forward!(BinaryOutputVisitor as CallWithValue<f64>: call(&self, value: f64) = Self::call_f64);
rt::forward!(BinaryOutputVisitor as CallWithValue<Ptr<string>>: call(&self, value: Ptr<string>) = Self::call_string);
rt::forward!(BinaryOutputVisitor as CallWithValue<Ptr<vector<IRObject, allocator<IRObject>>>>: call(&self, value: Ptr<vector<IRObject, allocator<IRObject>>>) = Self::call_ir_object);

pub static BINARY_HEADER: rt::Const<string_view> = rt::Const::new(string_view::of(c"FUZZTESTv1b"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryParseBuf {
    pub str_: Ptr<i8>,
    pub size: usize,
}

impl BinaryParseBuf {
    #[inline]
    pub unsafe fn empty(self) -> bool { self.size == 0 }

    #[inline]
    pub unsafe fn advance(&self, mut s: usize) {
        if s > self.size {
            s = self.size;
        }
        self.m().str_ = self.str_.add(s);
        self.m().size = self.size.wrapping_sub(s);
    }
}

pub unsafe fn binary_parse(obj: Ptr<IRObject>, buf: Ptr<BinaryParseBuf>, recursion_depth: i32) -> bool {
    if recursion_depth > MAX_PARSE_RECURSION_DEPTH {
        return false;
    }
    if buf.empty() {
        return false;
    }
    let h = BinaryFormatHeader::from_raw(*buf.str_.add(0));
    buf.advance(1);
    match h {
        BinaryFormatHeader::Empty => true,
        BinaryFormatHeader::UInt64 => {
            if buf.size < size_of::<usize>() {
                return false;
            }
            let mut t = obj.mutable_scalar::<usize, _, ()>();
            *t.m() = buf.str_.cast::<usize>().read_unaligned();
            buf.advance(size_of::<usize>());
            true
        }
        BinaryFormatHeader::Double => {
            if buf.size < size_of::<f64>() {
                return false;
            }
            let mut t = obj.mutable_scalar::<f64, _, ()>();
            *t.m() = buf.str_.cast::<f64>().read_unaligned();
            buf.advance(size_of::<f64>());
            true
        }
        BinaryFormatHeader::String => {
            if buf.size < size_of::<usize>() {
                return false;
            }
            let str_size: usize = buf.str_.cast::<usize>().read_unaligned();
            buf.advance(size_of::<usize>());
            if buf.size < str_size {
                return false;
            }
            {
                rt::scoped!(string, t = string::with_value_and_n(buf.str_, str_size, rt::zeroed!(allocator<i8>)));
                obj.mutable_scalar::<string, 3, Ptr<UnionStringBasicString>>().assign_move(t.p());
            }
            buf.advance(str_size);
            true
        }
        BinaryFormatHeader::Object => {
            if buf.size < size_of::<usize>() {
                return false;
            }
            let vec_size: usize = buf.str_.cast::<usize>().read_unaligned();
            buf.advance(size_of::<usize>());
            // This could happen for malformed inputs.
            if vec_size > buf.size {
                return false;
            }
            let v = obj.mutable_subs();
            v.reserve_2(vec_size);
            let mut i: usize = 0;
            while i < vec_size {
                if !binary_parse(v.emplace_back_2(), buf, recursion_depth + 1) {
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
        && rt::memcmp(str_.data().cast::<rt::c_void>(), BINARY_HEADER.p().data().cast::<rt::c_void>(), 11usize) == 0
}

/// Serializes `obj` as a string. This is used to persist the object on
/// files for reproducing bugs later.
pub unsafe fn serialize_ir_object(ret: Ptr<string>, obj: Ptr<IRObject>, binary_format: bool) {
    if binary_format {
        let mut offset: usize = 11;
        // Determine the output size before writing to the output to avoid
        // reallocation.
        // buf=
        obj.visit(Ptr::to(&mut BinaryOutputVisitor { buf: Ptr::null(), offset: offset.p() }));
        *ret.m() = string::new();
        let _out = rt::guard(ret);
        ret.resize(offset);
        rt::memcpy_inline(ret.data_mut().cast::<rt::c_void>(), BINARY_HEADER.p().data().cast::<rt::c_void>(), 11usize);
        offset = 11;
        obj.visit(Ptr::to(&mut BinaryOutputVisitor { buf: ret.data_mut(), offset: offset.p() }));
        core::mem::forget(_out);
        return;
    }
    str_cat(
        ret.raw(),
        Ptr::to(&mut AlphaNum::from_string_view(*HEADER.p())).raw(),
        Ptr::to(&mut AlphaNum::new(c"\n".p())).raw(),
    );
    let _out = rt::guard(ret);
    obj.visit(Ptr::to(&mut OutputVisitor { indent: 0, out: ret }));
    core::mem::forget(_out);
}

/// Parses `str` and returns an IRObject, or std::nullopt if the parsing failed.
/// TODO(lszekeres): Return StatusOr<IRObject>.
pub unsafe fn parse_ir_object(ret: Ptr<OptionalIRObject>, mut str_: string_view) {
    rt::scoped!(IRObject, object = IRObject::new());
    if is_in_binary_format(str_) {
        let mut buf = BinaryParseBuf { str_: str_.data(), size: str_.size() };
        buf.advance(11);
        if !binary_parse(object.p(), buf.p(), /* recursion_depth= */ 0) || !buf.empty() {
            *ret.m() = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
    } else {
        if !eq(read_token(str_.p()), *HEADER.p()) {
            *ret.m() = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
        if !parse_impl(object.p(), str_.p(), /* recursion_depth= */ 0) || !read_token(str_.p()).empty() {
            *ret.m() = OptionalIRObject::from_nullopt_t(NULLOPT);
            return;
        }
    }
    ret.construct_from_value(object.p());
}

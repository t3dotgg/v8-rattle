// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h

use crate::lib::algorithm::{CallWithValue, SortDispatch, __equal_to, unique};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalF32, OptionalF64Vector, OptionalU32Vector, OptionalUsizeVector, __optional_destruct_base,
    __optional_move_base, optional, optional_2, optional_3,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::container_utils::sort;
use crate::src::base::logging::{check_le, check_lt_2, cmp_le_impl_lhs_i32, v8_fatal};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatTypeSpecial, MAX_SET_SIZE, Type, Word32Type, Word64Type,
    WordType,
};
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::{stod, stof, stoul, stoull};
use rt::{Place as _, Ptr, Text as _};

/// TypeParser is used to construct a Type from a string literal.
/// It's primary use is the %check_turboshaft_type_of intrinsic, which allows
/// mjsunit tests to check the static type of expressions. Typically the string
/// has to have the format that Type::ToString() would produce.
///
/// Examples: "Word32", "Word64[30, 100]", "Float32{-1.02}", "Float64{3.2, 17.8}"
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParser {
    pub str_: string_view,
    pub zone: Ptr<Zone>,
    pub pos: usize,
}

impl TypeParser {
    #[inline]
    pub unsafe fn new(str_: string_view, zone: Ptr<Zone>) -> Self { Self { str_, zone, pos: 0 } }

    #[inline]
    pub unsafe fn parse(&self) -> optional_3<Type> {
        let type_ = self.parse_type();
        // Skip trailing whitespace.
        while self.pos < self.str_.length() && *self.str_.index(self.pos) as u8 == b' ' {
            self.m().pos = self.pos.wrapping_add(1);
        }
        if self.pos < self.str_.length() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        type_
    }

    #[inline]
    pub unsafe fn parse_range_float32_type(&self) -> optional_3<Float32Type> {
        if !self.consume_if(Ptr::to(&mut string_view::of(c"["))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let from = self.read_value_f32();
        if !from.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let to = self.read_value_f32();
        if !to.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c"]"))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        check_le!(*from.deref_mut(), *to.deref_mut(), c"*from <= *to");
        optional_3::from_value_4(Ptr::to(&mut Float32Type::range_with_min(
            *from.deref_mut(),
            *to.deref_mut(),
            self.zone,
        )))
    }

    #[inline]
    pub unsafe fn parse_range_float64_type(&self) -> optional_3<Float64Type> {
        if !self.consume_if(Ptr::to(&mut string_view::of(c"["))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let from = self.read_value_f64();
        if !from.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let to = self.read_value_f64();
        if !to.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c"]"))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        check_le!(*from.deref_mut(), *to.deref_mut(), c"*from <= *to");
        optional_3::from_value_4(Ptr::to(&mut Float64Type::range_with_min(
            *from.deref_mut(),
            *to.deref_mut(),
            self.zone,
        )))
    }

    #[inline]
    pub unsafe fn parse_range<const N: usize, T: Copy>(&self) -> optional_3<WordType<N>>
    where
        Self: ReadValue<T>,
        WordType<N>: Range<T>,
    {
        if !self.consume_if(Ptr::to(&mut string_view::of(c"["))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let from = <Self as ReadValue<T>>::read_value(self);
        if !from.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        let to = <Self as ReadValue<T>>::read_value(self);
        if !to.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c"]"))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value_4(Ptr::to(&mut <WordType<N> as Range<T>>::range(
            *from.deref_mut(),
            *to.deref_mut(),
            self.zone,
        )))
    }

    #[inline]
    pub unsafe fn parse_set<T: Copy, U: Copy, const N: i32>(&self) -> optional_3<T>
    where
        optional<
            vector<U, allocator<U>>,
            __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
        >: rt::Destroy,
        Self: ParseSetElements<U>,
        T: Set<U>,
    {
        if !self.consume_if(Ptr::to(&mut string_view::of(c"{"))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        rt::object!(optional<vector<U, allocator<U>>, __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>>, mut elements => <Self as ParseSetElements<U>>::parse_set_elements(self, elements.p()));
        if !elements.to_bool() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        if !self.consume_if(Ptr::to(&mut string_view::of(c"}"))) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        check_lt_2!(0, elements.arrow_mut_2().size(), c"0 < elements->size()");
        let _cmp = cmp_le_impl_lhs_i32(elements.arrow_mut_2().size(), N);
        rt::check!(_cmp, v8_fatal, c"elements->size() <= T::kMaxSetSize");
        optional_3::from_value_4(Ptr::to(&mut <T as Set<U>>::set(elements.deref_mut(), self.zone)))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn parse_set_elements<T: Copy>(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: ReadValue<T>,
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false> + SortDispatch,
        __equal_to: CallWithValue<T, T, T, T>,
    {
        rt::scoped!(vector<T, allocator<T>>, elements = vector::<T, allocator<T>>::new());
        if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
            *ret.m() = optional::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_value(elements.p());
            return;
        }
        loop {
            let element_opt = <Self as ReadValue<T>>::read_value(self);
            if !element_opt.to_bool() {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
            elements.push_back_copy(*element_opt.deref_mut());
            if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
                break;
            }
            if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
                *ret.m() = optional::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(elements.p());
        elements.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(elements.begin_mut(), elements.end_mut())),
            __wrap_iter::from_ptr(elements.end_mut()),
        );
        *ret.m() = optional::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value(elements.p());
    }

    #[inline]
    pub unsafe fn parse_set_elements_usize(&self, ret: Ptr<OptionalUsizeVector>) {
        rt::scoped!(vector<usize, allocator<usize>>, elements = vector::<usize, allocator<usize>>::new());
        if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
            *ret.m() = OptionalUsizeVector::from_value(elements.p());
            return;
        }
        loop {
            let element_opt = self.read_value_usize();
            if !element_opt.to_bool() {
                *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
            elements.push_back_copy_usize_2(*element_opt.deref_mut());
            if self.is_next(Ptr::to(&mut string_view::of(c"}"))) {
                break;
            }
            if !self.consume_if(Ptr::to(&mut string_view::of(c","))) {
                *ret.m() = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(elements.p());
        elements.erase_wrap_iter(
            __wrap_iter::from_ptr(unique(elements.begin_mut(), elements.end_mut())),
            __wrap_iter::from_ptr(elements.end_mut()),
        );
        *ret.m() = OptionalUsizeVector::from_value(elements.p());
    }

    #[inline]
    pub unsafe fn consume_if(&self, prefix: Ptr<string_view>) -> bool {
        if self.is_next(prefix) {
            self.m().pos = self.pos.wrapping_add(prefix.length());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_next(&self, prefix: Ptr<string_view>) -> bool {
        // Skip leading whitespace.
        while self.pos < self.str_.length() && *self.str_.index(self.pos) as u8 == b' ' {
            self.m().pos = self.pos.wrapping_add(1);
        }
        if self.pos >= self.str_.length() {
            return false;
        }
        let remaining_length = self.str_.length().wrapping_sub(self.pos);
        if prefix.length() > remaining_length {
            return false;
        }
        self.str_.compare_usize_with_pos2(self.pos, prefix.length(), *prefix, 0, prefix.length()) == 0
    }

    #[inline]
    pub unsafe fn read_value_f64(&self) -> optional_2<f64> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first(
                self.str_.cbegin().add(self.pos as isize),
                self.str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stod(s.p().raw(), read.p().raw());
        if read == 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        self.m().pos = self.pos.wrapping_add(read);
        optional_2::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_f32(&self) -> optional_2<f32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first(
                self.str_.cbegin().add(self.pos as isize),
                self.str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stof(s.p().raw(), read.p().raw());
        if read == 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        self.m().pos = self.pos.wrapping_add(read);
        optional_2::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_u32(&self) -> optional_2<u32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first(
                self.str_.cbegin().add(self.pos as isize),
                self.str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoul(s.p().raw(), read.p().raw(), 10) as u32;
        if read == 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        self.m().pos = self.pos.wrapping_add(read);
        optional_2::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_usize(&self) -> optional_2<usize> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first(
                self.str_.cbegin().add(self.pos as isize),
                self.str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoull(s.p().raw(), read.p().raw(), 10) as usize;
        if read == 0 {
            return optional_2::from_nullopt_t(NULLOPT);
        }
        self.m().pos = self.pos.wrapping_add(read);
        optional_2::from_value(result)
    }
}

pub trait ReadValue<T>: Sized {
    unsafe fn read_value(&self) -> optional_2<T>;
}

pub trait Range<T>: Sized {
    unsafe fn range(from: T, to: T, zone: Ptr<Zone>) -> Self;
}

pub trait ParseSetElements<T>: Sized {
    unsafe fn parse_set_elements(
        &self,
        ret: Ptr<
            optional<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >,
        >,
    );
}

pub trait Set<T>: Sized {
    unsafe fn set(elements: Ptr<vector<T, allocator<T>>>, zone: Ptr<Zone>) -> Self;
}

rt::forward!(TypeParser as ParseSetElements<f64>: parse_set_elements(&self, ret: Ptr<OptionalF64Vector>) = Self::parse_set_elements::<f64>);
rt::forward!(TypeParser as ParseSetElements<f32>: parse_set_elements(&self, ret: Ptr<OptionalF32>) = Self::parse_set_elements::<f32>);
rt::forward!(TypeParser as ParseSetElements<u32>: parse_set_elements(&self, ret: Ptr<OptionalU32Vector>) = Self::parse_set_elements::<u32>);
rt::forward!(TypeParser as ParseSetElements<usize>: parse_set_elements(&self, ret: Ptr<OptionalUsizeVector>) = Self::parse_set_elements_usize);
rt::forward!(TypeParser as ReadValue<f64>: read_value(&self) -> optional_2<f64> = Self::read_value_f64);
rt::forward!(TypeParser as ReadValue<f32>: read_value(&self) -> optional_2<f32> = Self::read_value_f32);
rt::forward!(TypeParser as ReadValue<u32>: read_value(&self) -> optional_2<u32> = Self::read_value_u32);
rt::forward!(TypeParser as ReadValue<usize>: read_value(&self) -> optional_2<usize> = Self::read_value_usize);

impl TypeParser {
    pub unsafe fn parse_type(&self) -> optional_3<Type> {
        if self.consume_if(Ptr::to(&mut string_view::of(c"Word32"))) {
            if self.is_next(Ptr::to(&mut string_view::of(c"{"))) {
                let mut t = rt::room!(optional_3<Word32Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Word32Type>({
                        t = self.parse_set::<Word32Type, u32, { MAX_SET_SIZE }>();
                        t.p()
                    })
                );
                return *v;
            }
            if self.is_next(Ptr::to(&mut string_view::of(c"["))) {
                let mut t = rt::room!(optional_3<Word32Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Word32Type>({
                        t = self.parse_range::<32, _>();
                        t.p()
                    })
                );
                return *v;
            }
            optional_3::from_value_word_type(Ptr::to(&mut Word32Type::any()))
        } else if self.consume_if(Ptr::to(&mut string_view::of(c"Word64"))) {
            if self.is_next(Ptr::to(&mut string_view::of(c"{"))) {
                let mut t = rt::room!(optional_3<Word64Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Word64Type>({
                        t = self.parse_set::<Word64Type, usize, { MAX_SET_SIZE }>();
                        t.p()
                    })
                );
                return *v;
            }
            if self.is_next(Ptr::to(&mut string_view::of(c"["))) {
                let mut t = rt::room!(optional_3<Word64Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Word64Type>({
                        t = self.parse_range::<64, _>();
                        t.p()
                    })
                );
                return *v;
            }
            optional_3::from_value_word_type(Ptr::to(&mut Word64Type::any()))
        } else if self.consume_if(Ptr::to(&mut string_view::of(c"Float32"))) {
            // TODO(nicohartmann@): Handle NaN.
            if self.is_next(Ptr::to(&mut string_view::of(c"{"))) {
                let mut t = rt::room!(optional_3<Float32Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Float32Type>({
                        t = self.parse_set::<Float32Type, f32, { FLOAT_TYPE_MAX_SET_SIZE }>();
                        t.p()
                    })
                );
                return *v;
            }
            if self.is_next(Ptr::to(&mut string_view::of(c"["))) {
                let mut t = rt::room!(optional_3<Float32Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Float32Type>({
                        t = self.parse_range_float32_type();
                        t.p()
                    })
                );
                return *v;
            }
            optional_3::<Type>::from_value_float64_type(Ptr::to(&mut Float64Type::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            )))
        } else if self.consume_if(Ptr::to(&mut string_view::of(c"Float64"))) {
            // TODO(nicohartmann@): Handle NaN.
            if self.is_next(Ptr::to(&mut string_view::of(c"{"))) {
                let mut t = rt::room!(optional_3<Float64Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Float64Type>({
                        t = self.parse_set::<Float64Type, f64, { FLOAT_TYPE_MAX_SET_SIZE }>();
                        t.p()
                    })
                );
                return *v;
            }
            if self.is_next(Ptr::to(&mut string_view::of(c"["))) {
                let mut t = rt::room!(optional_3<Float64Type>);
                rt::local!(
                    optional_3<Type>,
                    v = optional_3::<Type>::construct_from_optional::<Float64Type>({
                        t = self.parse_range_float64_type();
                        t.p()
                    })
                );
                return *v;
            }
            optional_3::<Type>::from_value_float64_type(Ptr::to(&mut Float64Type::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            )))
        } else {
            optional_3::<Type>::from_nullopt_t(NULLOPT)
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/type_parser.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

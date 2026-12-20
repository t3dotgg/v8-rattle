// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h

use crate::lib::algorithm::{CallWithLhs, SortDispatch, __equal_to, unique};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalF32, OptionalF64Vector, OptionalU32Vector, OptionalUsizeVector, __optional_destruct_base,
    __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use crate::src::base::container_utils::sort;
use crate::src::base::logging::{check_lt_4, cmp_le_impl_i32_lhs, v8_fatal};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, Float32Type, Float64Type, FloatType, FloatTypeSpecial, MAX_SET_SIZE, Type, Word32Type,
    Word64Type, WordType,
};
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::{stod, stof, stoul, stoull};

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
    pub zone: *mut Zone,
    pub pos: usize,
}

impl TypeParser {
    #[inline]
    pub unsafe fn new(str_: string_view, zone: *mut Zone) -> Self { Self { str_, zone, pos: 0 } }

    #[inline]
    pub unsafe fn parse(this: *mut Self) -> optional<Type> {
        let type_ = Self::parse_type(this);
        // Skip trailing whitespace.
        while (*this).pos < (*this).str_.length() && *(*this).str_.index((*this).pos) as u8 == b' ' {
            (*this).pos = (*this).pos.wrapping_add(1);
        }
        if (*this).pos < (*this).str_.length() {
            return optional::from_nullopt_t(NULLOPT);
        }
        type_
    }

    #[inline]
    pub unsafe fn parse_range<const N: usize, T: Copy>(this: *mut Self) -> optional<FloatType<N>>
    where
        Self: ReadValue<T>,
        T: CmpLeImpl,
        FloatType<N>: RangeWithMin<T>,
    {
        if !Self::consume_if(this, &string_view::of(c"[")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut from = <Self as ReadValue<T>>::read_value(this);
        if !from.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c",")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut to = <Self as ReadValue<T>>::read_value(this);
        if !to.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c"]")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let _cmp =
            <T as CmpLeImpl>::cmp_le_impl(*optional::deref_mut(&raw mut from), *optional::deref_mut(&raw mut to));
        rt::check!(_cmp, v8_fatal, c"*from <= *to");
        optional::from_value_4(&mut <FloatType<N> as RangeWithMin<T>>::range(
            *optional::deref_mut(&raw mut from),
            *optional::deref_mut(&raw mut to),
            (*this).zone,
        ))
    }

    #[inline]
    pub unsafe fn parse_range_word_type<const N: usize, T: Copy>(this: *mut Self) -> optional<WordType<N>>
    where
        Self: ReadValue_2<T>,
        WordType<N>: Range<T>,
    {
        if !Self::consume_if(this, &string_view::of(c"[")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut from = <Self as ReadValue_2<T>>::read_value(this);
        if !from.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c",")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut to = <Self as ReadValue_2<T>>::read_value(this);
        if !to.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c"]")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_value_4(&mut <WordType<N> as Range<T>>::range(
            *optional::deref_mut(&raw mut from),
            *optional::deref_mut(&raw mut to),
            (*this).zone,
        ))
    }

    #[inline]
    pub unsafe fn parse_set<T: Copy, U: Copy, const N: i32>(this: *mut Self) -> optional<T>
    where
        optional_2<
            vector<U, allocator<U>>,
            __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
        >: rt::Destroy,
        Self: ParseSetElements<U>,
        T: Set<U>,
    {
        if !Self::consume_if(this, &string_view::of(c"{")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut elements = rt::room::<
            optional_2<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >,
        >();
        <Self as ParseSetElements<U>>::parse_set_elements(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !optional_2::<
            vector<U, allocator<U>>,
            __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
        >::to_bool(&raw const elements)
        {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c"}")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        check_lt_4!(
            0,
            vector::size(optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::arrow_mut_2(&raw mut elements)),
            c"0 < elements->size()"
        );
        let _cmp = cmp_le_impl_i32_lhs(
            vector::size(optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::arrow_mut_2(&raw mut elements)),
            N,
        );
        rt::check!(_cmp, v8_fatal, c"elements->size() <= T::kMaxSetSize");
        optional::from_value_4(&mut <T as Set<U>>::set(
            optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::deref_mut(&raw mut elements),
            (*this).zone,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn parse_set_elements<T: Copy>(
        ret: *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
        this: *mut Self,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        Self: ReadValue<T>,
        *mut T: SortDispatch,
        __equal_to: CallWithLhs<T, T, bool, T, T>,
    {
        rt::scoped!(vector<T, allocator<T>>, elements = vector::<T, allocator<T>>::new());
        if Self::is_next(this, &string_view::of(c"}")) {
            *ret = optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_value(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = <Self as ReadValue<T>>::read_value(this);
            if !element_opt.to_bool() {
                *ret = optional_2::from_nullopt_t(NULLOPT);
                return;
            }
            vector::push_back_copy(&raw mut elements, *optional::deref_mut(&raw mut element_opt));
            if Self::is_next(this, &string_view::of(c"}")) {
                break;
            }
            if !Self::consume_if(this, &string_view::of(c",")) {
                *ret = optional_2::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(&raw mut elements);
        vector::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::from_ptr(unique(vector::begin_mut(&raw mut elements), vector::end_mut(&raw mut elements))),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut elements)),
        );
        *ret = optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_value(&raw mut elements);
    }

    #[inline]
    pub unsafe fn parse_set_word32_type(this: *mut Self) -> optional<Word32Type> {
        if !Self::consume_if(this, &string_view::of(c"{")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut elements = rt::room!(OptionalU32Vector);
        Self::parse_set_elements_u32(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !OptionalU32Vector::to_bool(&raw const elements) {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(this, &string_view::of(c"}")) {
            return optional::from_nullopt_t(NULLOPT);
        }
        check_lt_4!(
            0,
            vector::<u32, allocator<u32>>::size_u32(OptionalU32Vector::arrow_mut_2(&raw mut elements)),
            c"0 < elements->size()"
        );
        let _cmp = cmp_le_impl_i32_lhs(
            vector::<u32, allocator<u32>>::size_u32(OptionalU32Vector::arrow_mut_2(&raw mut elements)),
            MAX_SET_SIZE,
        );
        rt::check!(_cmp, v8_fatal, c"elements->size() <= T::kMaxSetSize");
        optional::from_value_4(&mut Word32Type::set_vector(
            OptionalU32Vector::deref_mut(&raw mut elements),
            (*this).zone,
        ))
    }

    #[inline]
    pub unsafe fn parse_set_elements_u32(ret: *mut OptionalU32Vector, this: *mut Self) {
        rt::scoped!(vector<u32, allocator<u32>>, elements = vector::<u32, allocator<u32>>::new());
        if Self::is_next(this, &string_view::of(c"}")) {
            *ret = OptionalU32Vector::from_value(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::read_value_u32(this);
            if !element_opt.to_bool() {
                *ret = OptionalU32Vector::from_nullopt_t(NULLOPT);
                return;
            }
            vector::<u32, allocator<u32>>::push_back_copy_u32(
                &raw mut elements,
                *optional::deref_mut(&raw mut element_opt),
            );
            if Self::is_next(this, &string_view::of(c"}")) {
                break;
            }
            if !Self::consume_if(this, &string_view::of(c",")) {
                *ret = OptionalU32Vector::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(&raw mut elements);
        vector::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::from_ptr(unique(vector::begin_mut(&raw mut elements), vector::end_mut(&raw mut elements))),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut elements)),
        );
        *ret = OptionalU32Vector::from_value(&raw mut elements);
    }

    #[inline]
    pub unsafe fn parse_set_elements_usize(ret: *mut OptionalUsizeVector, this: *mut Self) {
        rt::scoped!(vector<usize, allocator<usize>>, elements = vector::<usize, allocator<usize>>::new());
        if Self::is_next(this, &string_view::of(c"}")) {
            *ret = OptionalUsizeVector::from_value(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::read_value_usize(this);
            if !element_opt.to_bool() {
                *ret = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
            vector::<usize, allocator<usize>>::push_back_copy_usize_2(
                &raw mut elements,
                *optional::deref_mut(&raw mut element_opt),
            );
            if Self::is_next(this, &string_view::of(c"}")) {
                break;
            }
            if !Self::consume_if(this, &string_view::of(c",")) {
                *ret = OptionalUsizeVector::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort(&raw mut elements);
        vector::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::from_ptr(unique(vector::begin_mut(&raw mut elements), vector::end_mut(&raw mut elements))),
            __wrap_iter::from_ptr(vector::end_mut(&raw mut elements)),
        );
        *ret = OptionalUsizeVector::from_value(&raw mut elements);
    }

    #[inline]
    pub unsafe fn consume_if(this: *mut Self, prefix: *const string_view) -> bool {
        if Self::is_next(this, prefix) {
            (*this).pos = (*this).pos.wrapping_add((*prefix).length());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_next(this: *mut Self, prefix: *const string_view) -> bool {
        // Skip leading whitespace.
        while (*this).pos < (*this).str_.length() && *(*this).str_.index((*this).pos) as u8 == b' ' {
            (*this).pos = (*this).pos.wrapping_add(1);
        }
        if (*this).pos >= (*this).str_.length() {
            return false;
        }
        let remaining_length = (*this).str_.length().wrapping_sub((*this).pos);
        if (*prefix).length() > remaining_length {
            return false;
        }
        (*this).str_.compare_usize_with_pos2((*this).pos, (*prefix).length(), *prefix, 0, (*prefix).length()) == 0
    }

    #[inline]
    pub unsafe fn read_value_f64(this: *mut Self) -> optional<f64> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first::<_, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stod(&raw const s, &raw mut read);
        if read == 0 {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_f32(this: *mut Self) -> optional<f32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first::<_, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stof(&raw const s, &raw mut read);
        if read == 0 {
            return optional::<f32>::from_nullopt_t_f32(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_u32(this: *mut Self) -> optional<u32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first::<_, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoul(&raw const s, &raw mut read, 10) as u32;
        if read == 0 {
            return optional::<u32>::from_nullopt_t_u32(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_value(result)
    }

    #[inline]
    pub unsafe fn read_value_usize(this: *mut Self) -> optional<usize> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::scoped!(
            string,
            s = string::with_first::<_, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoull(&raw const s, &raw mut read, 10) as usize;
        if read == 0 {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_value(result)
    }
}

pub trait CmpLeImpl: Sized {
    unsafe fn cmp_le_impl(lhs: Self, rhs: Self) -> bool;
}

pub trait ReadValue<T>: Sized {
    unsafe fn read_value(this: *mut TypeParser) -> optional<T>;
}

pub trait ReadValue_2<T>: Sized {
    unsafe fn read_value(this: *mut TypeParser) -> optional<T>;
}

pub trait Range<T>: Sized {
    unsafe fn range(from: T, to: T, zone: *mut Zone) -> Self;
}

pub trait RangeWithMin<T>: Sized {
    unsafe fn range(min: T, max: T, zone: *mut Zone) -> Self;
}

pub trait ParseSetElements<T>: Sized {
    unsafe fn parse_set_elements(
        ret: *mut optional_2<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >,
        this: *mut TypeParser,
    );
}

pub trait Set<T>: Sized {
    unsafe fn set(elements: *const vector<T, allocator<T>>, zone: *mut Zone) -> Self;
}

rt::forward!(TypeParser as ParseSetElements<f64>: parse_set_elements(ret: *mut OptionalF64Vector, this: *mut Self) = Self::parse_set_elements::<f64>);
rt::forward!(TypeParser as ParseSetElements<f32>: parse_set_elements(ret: *mut OptionalF32, this: *mut Self) = Self::parse_set_elements::<f32>);
rt::forward!(TypeParser as ParseSetElements<usize>: parse_set_elements(ret: *mut OptionalUsizeVector, this: *mut Self) = Self::parse_set_elements_usize);
rt::forward!(TypeParser as ReadValue<f64>: read_value(this: *mut Self) -> optional<f64> = Self::read_value_f64);
rt::forward!(TypeParser as ReadValue<f32>: read_value(this: *mut Self) -> optional<f32> = Self::read_value_f32);
rt::forward!(TypeParser as ReadValue_2<u32>: read_value(this: *mut Self) -> optional<u32> = Self::read_value_u32);
rt::forward!(TypeParser as ReadValue_2<usize>: read_value(this: *mut Self) -> optional<usize> = Self::read_value_usize);

impl TypeParser {
    pub unsafe fn parse_type(this: *mut Self) -> optional<Type> {
        if Self::consume_if(this, &string_view::of(c"Word32")) {
            if Self::is_next(this, &string_view::of(c"{")) {
                return {
                    let mut t = rt::room!(optional<Word32Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set_word32_type(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(this, &string_view::of(c"[")) {
                return {
                    let mut t = rt::room!(optional<Word32Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range_word_type::<32, _>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::from_value_word_type(&mut Word32Type::any())
        } else if Self::consume_if(this, &string_view::of(c"Word64")) {
            if Self::is_next(this, &string_view::of(c"{")) {
                return {
                    let mut t = rt::room!(optional<Word64Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<Word64Type, _, { MAX_SET_SIZE }>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(this, &string_view::of(c"[")) {
                return {
                    let mut t = rt::room!(optional<Word64Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range_word_type::<64, _>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::from_value_word_type(&mut Word64Type::any())
        } else if Self::consume_if(this, &string_view::of(c"Float32")) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::is_next(this, &string_view::of(c"{")) {
                return {
                    let mut t = rt::room!(optional<Float32Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<Float32Type, f32, { FLOAT_TYPE_MAX_SET_SIZE }>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(this, &string_view::of(c"[")) {
                return {
                    let mut t = rt::room!(optional<Float32Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range::<32, _>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_value_float64_type(&mut Float64Type::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            ))
        } else if Self::consume_if(this, &string_view::of(c"Float64")) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::is_next(this, &string_view::of(c"{")) {
                return {
                    let mut t = rt::room!(optional<Float64Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<Float64Type, f64, { FLOAT_TYPE_MAX_SET_SIZE }>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(this, &string_view::of(c"[")) {
                return {
                    let mut t = rt::room!(optional<Float64Type>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range::<64, _>(this);
                        optional::construct_from_optional(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_value_float64_type(&mut Float64Type::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            ))
        } else {
            optional::<Type>::from_nullopt_t(NULLOPT)
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/compiler/turboshaft/type_parser.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

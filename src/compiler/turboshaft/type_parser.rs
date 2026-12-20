// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h

use crate::lib::algorithm::{SortDispatch, Unique, unique};
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseF32Vector, OptionalMoveBaseF64Vector, OptionalMoveBaseU32Vector,
    OptionalMoveBaseUsizeVector_2, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::split_buffer::__split_buffer;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorElementOfImplCorpusTypeAllocator, VectorF32Allocator, VectorF64Allocator, VectorU32Allocator, vector,
};
use crate::src::base::container_utils::sort;
use crate::src::base::logging::{CmpLeImpl_2, check_lt_4, v8_fatal};
use crate::src::compiler::turboshaft::types::{
    FLOAT_TYPE_MAX_SET_SIZE, FloatType, FloatTypeSpecial, MAX_SET_SIZE, Range, Range_2, Set_3, Type, WordType,
};
use crate::src::copies::base::logging::cmp_le_impl_usize_3;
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
    pub str_: basic_string_view<i8, CharTraitsI8>,
    pub zone: *mut Zone,
    pub pos: usize,
}

impl TypeParser {
    #[inline]
    pub unsafe fn new(str_: basic_string_view<i8, CharTraitsI8>, zone: *mut Zone) -> Self {
        Self { str_, zone, pos: 0 }
    }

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
        T: CmpLeImpl_2,
        FloatType<N>: Range_2<T>,
    {
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"[".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut from = <Self as ReadValue<T>>::read_value(this);
        if !from.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c",".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut to = <Self as ReadValue<T>>::read_value(this);
        if !to.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let _cmp = <T as CmpLeImpl_2>::cmp_le_impl(
            *optional::<T>::deref_mut(&raw mut from),
            *optional::<T>::deref_mut(&raw mut to),
        );
        rt::check!(_cmp, v8_fatal, c"*from <= *to");
        optional::from_v_5(&mut <FloatType<N> as Range_2<T>>::range(
            *optional::<T>::deref_mut(&raw mut from),
            *optional::<T>::deref_mut(&raw mut to),
            (*this).zone,
        ))
    }

    #[inline]
    pub unsafe fn parse_range_word_type<const N: usize, T: Copy>(this: *mut Self) -> optional<WordType<N>>
    where
        Self: ReadValue<T>,
        WordType<N>: Range<T>,
    {
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"[".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut from = <Self as ReadValue<T>>::read_value(this);
        if !from.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c",".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        let mut to = <Self as ReadValue<T>>::read_value(this);
        if !to.to_bool() {
            return optional::from_nullopt_t(NULLOPT);
        }
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"]".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v_5(&mut <WordType<N> as Range<T>>::range(
            *optional::<T>::deref_mut(&raw mut from),
            *optional::<T>::deref_mut(&raw mut to),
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
        T: Set_3<U>,
    {
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"{".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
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
        if !Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            return optional::from_nullopt_t(NULLOPT);
        }
        check_lt_4!(
            0,
            vector::<U, allocator<U>>::size(optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::arrow_mut_2(&raw mut elements)),
            c"0 < elements->size()"
        );
        let _cmp = cmp_le_impl_usize_3(
            vector::<U, allocator<U>>::size(optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::arrow_mut_2(&raw mut elements)),
            N,
        );
        rt::check!(_cmp, v8_fatal, c"elements->size() <= T::kMaxSetSize");
        optional::from_v_5(&mut <T as Set_3<U>>::set(
            optional_2::<
                vector<U, allocator<U>>,
                __optional_move_base<vector<U, allocator<U>>, __optional_destruct_base<vector<U, allocator<U>>>>,
            >::deref_mut(&raw mut elements),
            (*this).zone,
        ))
    }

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
        __wrap_iter<*mut T>: Unique,
    {
        rt::scoped!(vector<T, allocator<T>>, elements = vector::<T, allocator<T>>::new());
        if Self::is_next(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            *ret = optional_2::<
                vector<T, allocator<T>>,
                __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
            >::from_v(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = <Self as ReadValue<T>>::read_value(this);
            if !element_opt.to_bool() {
                *ret = optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
            vector::<T, allocator<T>>::push_back(&raw mut elements, *optional::<T>::deref_mut(&raw mut element_opt));
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"}".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::consume_if(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c",".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret = optional_2::<
                    vector<T, allocator<T>>,
                    __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
                >::from_nullopt_t(NULLOPT);
                return;
            }
        }
        sort::<vector<T, allocator<T>>, __wrap_iter<*mut T>>(&raw mut elements);
        vector::<T, allocator<T>>::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::<*const T>::from_ptr(unique::<__wrap_iter<*mut T>>(
                vector::<T, allocator<T>>::begin(&raw mut elements),
                vector::<T, allocator<T>>::end(&raw mut elements),
            )),
            __wrap_iter::<*const T>::from_ptr(vector::<T, allocator<T>>::end(&raw mut elements)),
        );
        *ret = optional_2::<
            vector<T, allocator<T>>,
            __optional_move_base<vector<T, allocator<T>>, __optional_destruct_base<vector<T, allocator<T>>>>,
        >::from_v(&raw mut elements);
    }

    #[inline]
    pub unsafe fn parse_set_elements_usize(
        ret: *mut optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>,
        this: *mut Self,
    ) {
        rt::scoped!(VectorElementOfImplCorpusTypeAllocator, elements = VectorElementOfImplCorpusTypeAllocator::new());
        if Self::is_next(
            this,
            &basic_string_view::<i8, CharTraitsI8> { __data: c"}".as_ptr(), __size: 1, _of: std::marker::PhantomData },
        ) {
            *ret = optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_v(
                &raw mut elements,
            );
            return;
        }
        loop {
            let mut element_opt = Self::read_value_usize(this);
            if !element_opt.to_bool() {
                *ret =
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
                        NULLOPT,
                    );
                return;
            }
            VectorElementOfImplCorpusTypeAllocator::push_back_usize_2(
                &raw mut elements,
                *optional::<usize>::deref_mut(&raw mut element_opt),
            );
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"}".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::consume_if(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c",".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret =
                    optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_nullopt_t(
                        NULLOPT,
                    );
                return;
            }
        }
        sort::<VectorElementOfImplCorpusTypeAllocator, __wrap_iter<*mut usize>>(&raw mut elements);
        VectorElementOfImplCorpusTypeAllocator::erase_wrap_iter(
            &raw mut elements,
            __wrap_iter::<*const usize>::from_ptr(unique::<__wrap_iter<*mut usize>>(
                VectorElementOfImplCorpusTypeAllocator::begin(&raw mut elements),
                VectorElementOfImplCorpusTypeAllocator::end(&raw mut elements),
            )),
            __wrap_iter::<*const usize>::from_ptr(VectorElementOfImplCorpusTypeAllocator::end(&raw mut elements)),
        );
        *ret = optional_2::<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>::from_v(
            &raw mut elements,
        );
    }

    #[inline]
    pub unsafe fn consume_if(this: *mut Self, prefix: *const basic_string_view<i8, CharTraitsI8>) -> bool {
        if Self::is_next(this, prefix) {
            (*this).pos = (*this).pos.wrapping_add((*prefix).length());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_next(this: *mut Self, prefix: *const basic_string_view<i8, CharTraitsI8>) -> bool {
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
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stod(s, &raw mut read);
        if read == 0 {
            return optional::<f64>::from_nullopt_t_f64(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_v(result)
    }

    #[inline]
    pub unsafe fn read_value_f32(this: *mut Self) -> optional<f32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stof(s, &raw mut read);
        if read == 0 {
            return optional::<f32>::from_nullopt_t_f32(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_v(result)
    }

    #[inline]
    pub unsafe fn read_value_u32(this: *mut Self) -> optional<u32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoul(s, &raw mut read, 10) as u32;
        if read == 0 {
            return optional::<u32>::from_nullopt_t_u32(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_v(result)
    }

    #[inline]
    pub unsafe fn read_value_usize(this: *mut Self) -> optional<usize> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::object!(
            basic_string<i8>,
            s = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const i8>, ()>(
                (*this).str_.cbegin().add((*this).pos as isize),
                (*this).str_.cend(),
                rt::zeroed!(allocator<i8>)
            )
        );
        let result = stoull(s, &raw mut read, 10) as usize;
        if read == 0 {
            return optional::<usize>::from_nullopt_t_nullopt_t(NULLOPT);
        }
        (*this).pos = (*this).pos.wrapping_add(read);
        optional::from_v(result)
    }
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

impl ParseSetElements<f64> for TypeParser {
    #[inline(always)]
    unsafe fn parse_set_elements(ret: *mut optional_2<VectorF64Allocator, OptionalMoveBaseF64Vector>, this: *mut Self) {
        TypeParser::parse_set_elements::<f64>(ret, this)
    }
}

impl ParseSetElements<f32> for TypeParser {
    #[inline(always)]
    unsafe fn parse_set_elements(ret: *mut optional_2<VectorF32Allocator, OptionalMoveBaseF32Vector>, this: *mut Self) {
        TypeParser::parse_set_elements::<f32>(ret, this)
    }
}

impl ParseSetElements<u32> for TypeParser {
    #[inline(always)]
    unsafe fn parse_set_elements(ret: *mut optional_2<VectorU32Allocator, OptionalMoveBaseU32Vector>, this: *mut Self) {
        TypeParser::parse_set_elements::<u32>(ret, this)
    }
}

impl ParseSetElements<usize> for TypeParser {
    #[inline(always)]
    unsafe fn parse_set_elements(
        ret: *mut optional_2<VectorElementOfImplCorpusTypeAllocator, OptionalMoveBaseUsizeVector_2>,
        this: *mut Self,
    ) {
        TypeParser::parse_set_elements_usize(ret, this)
    }
}

pub trait ReadValue<T>: Sized {
    unsafe fn read_value(this: *mut TypeParser) -> optional<T>;
}

impl ReadValue<f64> for TypeParser {
    #[inline(always)]
    unsafe fn read_value(this: *mut Self) -> optional<f64> { TypeParser::read_value_f64(this) }
}

impl ReadValue<f32> for TypeParser {
    #[inline(always)]
    unsafe fn read_value(this: *mut Self) -> optional<f32> { TypeParser::read_value_f32(this) }
}

impl ReadValue<u32> for TypeParser {
    #[inline(always)]
    unsafe fn read_value(this: *mut Self) -> optional<u32> { TypeParser::read_value_u32(this) }
}

impl ReadValue<usize> for TypeParser {
    #[inline(always)]
    unsafe fn read_value(this: *mut Self) -> optional<usize> { TypeParser::read_value_usize(this) }
}

impl TypeParser {
    pub unsafe fn parse_type(this: *mut Self) -> optional<Type> {
        if Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> {
                __data: c"Word32".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"{".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<WordType<32>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<WordType<32>, u32, { MAX_SET_SIZE }>(this);
                        optional::<Type>::construct_from_optional_move::<WordType<32>>(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"[".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<WordType<32>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range_word_type::<32, u32>(this);
                        optional::<Type>::construct_from_optional_move::<WordType<32>>(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_v_word_type::<32>(&mut WordType::<32>::any())
        } else if Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> {
                __data: c"Word64".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"{".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<WordType<64>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<WordType<64>, usize, { MAX_SET_SIZE }>(this);
                        optional::<Type>::construct_from_optional_move::<WordType<64>>(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"[".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<WordType<64>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range_word_type::<64, usize>(this);
                        optional::<Type>::construct_from_optional_move::<WordType<64>>(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_v_word_type::<64>(&mut WordType::<64>::any())
        } else if Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> {
                __data: c"Float32".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"{".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<FloatType<32>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<FloatType<32>, f32, { FLOAT_TYPE_MAX_SET_SIZE }>(this);
                        optional::<Type>::construct_from_optional_move::<FloatType<32>>(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"[".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<FloatType<32>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range::<32, f32>(this);
                        optional::<Type>::construct_from_optional_move::<FloatType<32>>(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_v_float64_type(&mut FloatType::<64>::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            ))
        } else if Self::consume_if(
            this,
            &basic_string_view::<i8, CharTraitsI8> {
                __data: c"Float64".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"{".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<FloatType<64>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_set::<FloatType<64>, f64, { FLOAT_TYPE_MAX_SET_SIZE }>(this);
                        optional::<Type>::construct_from_optional_move::<FloatType<64>>(v, &raw mut t);
                        *v
                    }
                };
            }
            if Self::is_next(
                this,
                &basic_string_view::<i8, CharTraitsI8> {
                    __data: c"[".as_ptr(),
                    __size: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t = rt::room!(optional<FloatType<64>>);
                    {
                        rt::local!(v, optional<Type>);
                        t = Self::parse_range::<64, f64>(this);
                        optional::<Type>::construct_from_optional_move::<FloatType<64>>(v, &raw mut t);
                        *v
                    }
                };
            }
            optional::<Type>::from_v_float64_type(&mut FloatType::<64>::any(
                FloatTypeSpecial::NaN as u32 | FloatTypeSpecial::MinusZero as u32,
            ))
        } else {
            optional::<Type>::from_nullopt_t(NULLOPT)
        }
    }
}

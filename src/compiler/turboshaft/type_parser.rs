// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h

use crate::lib::__algorithm::unique::{
    unique___wrap_iter_f32_ptr, unique___wrap_iter_f64_ptr, unique___wrap_iter_u32_ptr, unique___wrap_iter_usize_ptr,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::{
    __Cr_optional_15d95, __Cr_optional_695cf, __optional_move_base_vector_f32_0, __optional_move_base_vector_f64_0,
    __optional_move_base_vector_u32_0, __optional_move_base_vector_usize_0,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_BigO, vector_ElementOfImplCorpusType, vector_f32, vector_f64};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::container_utils::{sort_vector_f32, sort_vector_f64, sort_vector_u32, sort_vector_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::turboshaft::types::{
    FloatType, Type, WordType, kMinusZero, kNaN, turboshaft_kMaxSetSize_a5b73, turboshaft_kMaxSetSize_e2510,
};
use crate::src::copies::base::logging::{CmpLEImpl_f32_f32, CmpLEImpl_f64_f64, CmpLEImpl_usize_i32, CmpLTImpl_i32_usize};
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::{stod, stof, stoul, stoull};

impl TypeParser {
    pub unsafe fn ParseType(this: *mut Self) -> __Cr_optional_15d95<Type> {
        if Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"Word32".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"{".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_2 = rt::room!(__Cr_optional_15d95<WordType<32>>);
                    {
                        rt::local!(v_1, __Cr_optional_15d95<Type>);
                        t_2 = Self::ParseSet_Word32Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_7a581::<32>(v_1, &raw mut t_2);
                        *v_1
                    }
                };
            }
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"[".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_4 = rt::room!(__Cr_optional_15d95<WordType<32>>);
                    {
                        rt::local!(v_3, __Cr_optional_15d95<Type>);
                        t_4 = Self::ParseRange_Word32Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_7a581::<32>(v_3, &raw mut t_4);
                        *v_3
                    }
                };
            }
            __Cr_optional_15d95::<Type>::__Cr_new_T_389_9018d::<32>(&mut WordType::<32>::turboshaft_Any_a89b2())
        } else if Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"Word64".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"{".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_6 = rt::room!(__Cr_optional_15d95<WordType<64>>);
                    {
                        rt::local!(v_5, __Cr_optional_15d95<Type>);
                        t_6 = Self::ParseSet_Word64Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_7a581::<64>(v_5, &raw mut t_6);
                        *v_5
                    }
                };
            }
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"[".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_8 = rt::room!(__Cr_optional_15d95<WordType<64>>);
                    {
                        rt::local!(v_7, __Cr_optional_15d95<Type>);
                        t_8 = Self::ParseRange_Word64Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_7a581::<64>(v_7, &raw mut t_8);
                        *v_7
                    }
                };
            }
            __Cr_optional_15d95::<Type>::__Cr_new_T_389_9018d::<64>(&mut WordType::<64>::turboshaft_Any_2fdb6())
        } else if Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"Float32".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"{".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_10 = rt::room!(__Cr_optional_15d95<FloatType<32>>);
                    {
                        rt::local!(v_9, __Cr_optional_15d95<Type>);
                        t_10 = Self::ParseSet_Float32Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_427ab::<32>(v_9, &raw mut t_10);
                        *v_9
                    }
                };
            }
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"[".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_12 = rt::room!(__Cr_optional_15d95<FloatType<32>>);
                    {
                        rt::local!(v_11, __Cr_optional_15d95<Type>);
                        t_12 = Self::ParseRange_Float32Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_427ab::<32>(v_11, &raw mut t_12);
                        *v_11
                    }
                };
            }
            __Cr_optional_15d95::<Type>::new_Float64Type_0(&mut FloatType::<64>::turboshaft_Any_u32_09bcf(
                kNaN | kMinusZero,
            ))
        } else if Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"Float64".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
        ) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"{".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_14 = rt::room!(__Cr_optional_15d95<FloatType<64>>);
                    {
                        rt::local!(v_13, __Cr_optional_15d95<Type>);
                        t_14 = Self::ParseSet_Float64Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_427ab::<64>(v_13, &raw mut t_14);
                        *v_13
                    }
                };
            }
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"[".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                return {
                    let mut t_16 = rt::room!(__Cr_optional_15d95<FloatType<64>>);
                    {
                        rt::local!(v_15, __Cr_optional_15d95<Type>);
                        t_16 = Self::ParseRange_Float64Type(this);
                        __Cr_optional_15d95::<Type>::__Cr_ctor_T_411_427ab::<64>(v_15, &raw mut t_16);
                        *v_15
                    }
                };
            }
            __Cr_optional_15d95::<Type>::new_Float64Type_0(&mut FloatType::<64>::turboshaft_Any_u32_09bcf(
                kNaN | kMinusZero,
            ))
        } else {
            __Cr_optional_15d95::<Type>::__Cr_new_nullopt_t_7c9c5(nullopt)
        }
    }
}

/// TypeParser is used to construct a Type from a string literal.
/// It's primary use is the %CheckTurboshaftTypeOf intrinsic, which allows
/// mjsunit tests to check the static type of expressions. Typically the string
/// has to have the format that Type::ToString() would produce.
///
/// Examples: "Word32", "Word64[30, 100]", "Float32{-1.02}", "Float64{3.2, 17.8}"
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParser {
    pub str_: basic_string_view<i8, char_traits_i8>,
    pub zone_: *mut Zone,
    pub pos_: usize,
}

impl TypeParser {
    #[inline]
    pub unsafe fn new(str_: basic_string_view<i8, char_traits_i8>, zone: *mut Zone) -> Self {
        Self { str_, zone_: zone, pos_: 0 }
    }

    #[inline]
    pub unsafe fn Parse(this: *mut Self) -> __Cr_optional_15d95<Type> {
        let type_ = Self::ParseType(this);
        // Skip trailing whitespace.
        while (*this).pos_ < (*this).str_.length() && *(*this).str_.op_index((*this).pos_) as u8 == b' ' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
        if (*this).pos_ < (*this).str_.length() {
            return __Cr_optional_15d95::<Type>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        type_
    }

    #[inline]
    pub unsafe fn ParseRange_Float32Type(this: *mut Self) -> __Cr_optional_15d95<FloatType<32>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"[".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut from = Self::ReadValue_f32(this);
        if !from.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c",".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut to = Self::ReadValue_f32(this);
        if !to.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"]".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLEImpl_f32_f32(
            *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut to),
        );
        rt::check!(_cmp, V8_Fatal, c"*from <= *to");
        __Cr_optional_15d95::<FloatType<32>>::__Cr_new_T_389_566ab(&mut FloatType::<32>::Range(
            *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Float64Type(this: *mut Self) -> __Cr_optional_15d95<FloatType<64>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"[".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut from = Self::ReadValue_f64(this);
        if !from.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c",".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut to = Self::ReadValue_f64(this);
        if !to.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"]".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLEImpl_f64_f64(
            *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut to),
        );
        rt::check!(_cmp, V8_Fatal, c"*from <= *to");
        __Cr_optional_15d95::<FloatType<64>>::__Cr_new_T_389_566ab(&mut FloatType::<64>::Range_f64_f64_Zone_ptr(
            *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Word32Type(this: *mut Self) -> __Cr_optional_15d95<WordType<32>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"[".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut from = Self::ReadValue_u32(this);
        if !from.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c",".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut to = Self::ReadValue_u32(this);
        if !to.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"]".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<WordType<32>>::__Cr_new_T_389_566ab(&mut WordType::<32>::Range(
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Word64Type(this: *mut Self) -> __Cr_optional_15d95<WordType<64>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"[".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut from = Self::ReadValue_usize(this);
        if !from.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c",".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut to = Self::ReadValue_usize(this);
        if !to.__Cr_to_bool_const_b2e93() {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"]".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        __Cr_optional_15d95::<WordType<64>>::__Cr_new_T_389_566ab(&mut WordType::<64>::Range_usize(
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut from),
            *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Float32Type(this: *mut Self) -> __Cr_optional_15d95<FloatType<32>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"{".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut elements = rt::room!(__Cr_optional_695cf<vector_f32, __optional_move_base_vector_f32_0>);
        Self::ParseSetElements_f32(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !__Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_to_bool_const_a5a8d(
            &raw const elements,
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(
            0,
            vector_f32::size(
                __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_f32::size(
                __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
            turboshaft_kMaxSetSize_a5b73,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        __Cr_optional_15d95::<FloatType<32>>::__Cr_new_T_389_566ab(&mut FloatType::<32>::Set(
            __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_op_deref_6c06b(
                &raw mut elements,
            ),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Float64Type(this: *mut Self) -> __Cr_optional_15d95<FloatType<64>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"{".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut elements = rt::room!(__Cr_optional_695cf<vector_f64, __optional_move_base_vector_f64_0>);
        Self::ParseSetElements_f64(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !__Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_to_bool_const_a5a8d(
            &raw const elements,
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<FloatType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(
            0,
            vector_f64::size(
                __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_f64::size(
                __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
            turboshaft_kMaxSetSize_a5b73,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        __Cr_optional_15d95::<FloatType<64>>::__Cr_new_T_389_566ab(&mut FloatType::<64>::Set_vector_f64_ref_Zone_ptr(
            __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_op_deref_6c06b(
                &raw mut elements,
            ),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Word32Type(this: *mut Self) -> __Cr_optional_15d95<WordType<32>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"{".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut elements = rt::room!(__Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0>);
        Self::ParseSetElements_u32(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !__Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_to_bool_const_a5a8d(
            &raw const elements,
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<32>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(
            0,
            vector_BigO::size(
                __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_BigO::size(
                __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_op_arrow_85e75(
                    &raw mut elements,
                ),
            ),
            turboshaft_kMaxSetSize_e2510,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        __Cr_optional_15d95::<WordType<32>>::__Cr_new_T_389_566ab(&mut WordType::<32>::Set(
            __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_op_deref_6c06b(
                &raw mut elements,
            ),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Word64Type(this: *mut Self) -> __Cr_optional_15d95<WordType<64>> {
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"{".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let mut elements =
            rt::room!(__Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>);
        Self::ParseSetElements_usize(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !__Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_to_bool_const_a5a8d(&raw const elements) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        if !Self::ConsumeIf(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            return __Cr_optional_15d95::<WordType<64>>::__Cr_new_nullopt_t_7c9c5(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(
            0,
            vector_ElementOfImplCorpusType::size(__Cr_optional_695cf::<
                vector_ElementOfImplCorpusType,
                __optional_move_base_vector_usize_0,
            >::__Cr_op_arrow_85e75(&raw mut elements)),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_ElementOfImplCorpusType::size(__Cr_optional_695cf::<
                vector_ElementOfImplCorpusType,
                __optional_move_base_vector_usize_0,
            >::__Cr_op_arrow_85e75(&raw mut elements)),
            turboshaft_kMaxSetSize_e2510,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        __Cr_optional_15d95::<WordType<64>>::__Cr_new_T_389_566ab(&mut WordType::<64>::Set_vector_usize_ref(__Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_op_deref_6c06b(&raw mut elements), (*this).zone_))
    }

    #[inline]
    pub unsafe fn ParseSetElements_f64(
        ret: *mut __Cr_optional_695cf<vector_f64, __optional_move_base_vector_f64_0>,
        this: *mut Self,
    ) {
        let mut elements = vector_f64::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            *ret = __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_new_T_389_1142f(
                &raw mut elements,
            );
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_f64(this);
            if !element_opt.__Cr_to_bool_const_b2e93() {
                *ret = __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
            vector_f64::__Cr_push_back_T_7444b(
                &raw mut elements,
                *__Cr_optional_15d95::<f64>::__Cr_op_deref_67575(&raw mut element_opt),
            );
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"}".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::ConsumeIf(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c",".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret = __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
        }
        sort_vector_f64(&raw mut elements);
        vector_f64::__Cr_erase_T_T_dadc1(
            &raw mut elements,
            __wrap_iter::<*const f64>::new_T_56(unique___wrap_iter_f64_ptr(
                vector_f64::begin(&raw mut elements),
                vector_f64::end(&raw mut elements),
            )),
            __wrap_iter::<*const f64>::new_T_56(vector_f64::end(&raw mut elements)),
        );
        *ret = __Cr_optional_695cf::<vector_f64, __optional_move_base_vector_f64_0>::__Cr_new_T_389_1142f(
            &raw mut elements,
        );
    }

    #[inline]
    pub unsafe fn ParseSetElements_f32(
        ret: *mut __Cr_optional_695cf<vector_f32, __optional_move_base_vector_f32_0>,
        this: *mut Self,
    ) {
        let mut elements = vector_f32::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            *ret = __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_new_T_389_1142f(
                &raw mut elements,
            );
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_f32(this);
            if !element_opt.__Cr_to_bool_const_b2e93() {
                *ret = __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
            vector_f32::__Cr_push_back_T_7444b(
                &raw mut elements,
                *__Cr_optional_15d95::<f32>::__Cr_op_deref_67575(&raw mut element_opt),
            );
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"}".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::ConsumeIf(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c",".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret = __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
        }
        sort_vector_f32(&raw mut elements);
        vector_f32::__Cr_erase_T_T_dadc1(
            &raw mut elements,
            __wrap_iter::<*const f32>::new_T_56(unique___wrap_iter_f32_ptr(
                vector_f32::begin(&raw mut elements),
                vector_f32::end(&raw mut elements),
            )),
            __wrap_iter::<*const f32>::new_T_56(vector_f32::end(&raw mut elements)),
        );
        *ret = __Cr_optional_695cf::<vector_f32, __optional_move_base_vector_f32_0>::__Cr_new_T_389_1142f(
            &raw mut elements,
        );
    }

    #[inline]
    pub unsafe fn ParseSetElements_u32(
        ret: *mut __Cr_optional_695cf<vector_BigO, __optional_move_base_vector_u32_0>,
        this: *mut Self,
    ) {
        let mut elements = vector_BigO::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_T_389_1142f(
                &raw mut elements,
            );
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_u32(this);
            if !element_opt.__Cr_to_bool_const_b2e93() {
                *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
            vector_BigO::__Cr_push_back_T_7444b(
                &raw mut elements,
                *__Cr_optional_15d95::<u32>::__Cr_op_deref_67575(&raw mut element_opt),
            );
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"}".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::ConsumeIf(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c",".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_nullopt_t_77985(
                    nullopt,
                );
                return;
            }
        }
        sort_vector_u32(&raw mut elements);
        vector_BigO::__Cr_erase_T_T_dadc1(
            &raw mut elements,
            __wrap_iter::<*const u32>::new_T_56(unique___wrap_iter_u32_ptr(
                vector_BigO::begin(&raw mut elements),
                vector_BigO::end(&raw mut elements),
            )),
            __wrap_iter::<*const u32>::new_T_56(vector_BigO::end(&raw mut elements)),
        );
        *ret = __Cr_optional_695cf::<vector_BigO, __optional_move_base_vector_u32_0>::__Cr_new_T_389_1142f(
            &raw mut elements,
        );
    }

    #[inline]
    pub unsafe fn ParseSetElements_usize(
        ret: *mut __Cr_optional_695cf<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>,
        this: *mut Self,
    ) {
        let mut elements = vector_ElementOfImplCorpusType::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(
            this,
            &basic_string_view::<i8, char_traits_i8> {
                __data_: c"}".as_ptr(),
                __size_: 1,
                _of: std::marker::PhantomData,
            },
        ) {
            *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_T_389_1142f(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_usize(this);
            if !element_opt.__Cr_to_bool_const_b2e93() {
                *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
            vector_ElementOfImplCorpusType::__Cr_push_back_usize_ref_dd770(
                &raw mut elements,
                *__Cr_optional_15d95::<usize>::__Cr_op_deref_67575(&raw mut element_opt),
            );
            if Self::IsNext(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c"}".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                break;
            }
            if !Self::ConsumeIf(
                this,
                &basic_string_view::<i8, char_traits_i8> {
                    __data_: c",".as_ptr(),
                    __size_: 1,
                    _of: std::marker::PhantomData,
                },
            ) {
                *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_nullopt_t_77985(nullopt);
                return;
            }
        }
        sort_vector_usize(&raw mut elements);
        vector_ElementOfImplCorpusType::__Cr_erase_T_T_dadc1(
            &raw mut elements,
            __wrap_iter::<*const usize>::new_T_56(unique___wrap_iter_usize_ptr(
                vector_ElementOfImplCorpusType::begin(&raw mut elements),
                vector_ElementOfImplCorpusType::end(&raw mut elements),
            )),
            __wrap_iter::<*const usize>::new_T_56(vector_ElementOfImplCorpusType::end(&raw mut elements)),
        );
        *ret = __Cr_optional_695cf::<vector_ElementOfImplCorpusType, __optional_move_base_vector_usize_0>::__Cr_new_T_389_1142f(&raw mut elements);
    }

    #[inline]
    pub unsafe fn ConsumeIf(this: *mut Self, prefix: *const basic_string_view<i8, char_traits_i8>) -> bool {
        if Self::IsNext(this, prefix) {
            (*this).pos_ = (*this).pos_.wrapping_add((*prefix).length());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn IsNext(this: *mut Self, prefix: *const basic_string_view<i8, char_traits_i8>) -> bool {
        // Skip leading whitespace.
        while (*this).pos_ < (*this).str_.length() && *(*this).str_.op_index((*this).pos_) as u8 == b' ' {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
        if (*this).pos_ >= (*this).str_.length() {
            return false;
        }
        let remaining_length = (*this).str_.length().wrapping_sub((*this).pos_);
        if (*prefix).length() > remaining_length {
            return false;
        }
        (*this).str_.compare_usize_usize_string_view_usize_usize_const(
            (*this).pos_,
            (*prefix).length(),
            *prefix,
            0,
            (*prefix).length(),
        ) == 0
    }

    #[inline]
    pub unsafe fn ReadValue_f64(this: *mut Self) -> __Cr_optional_15d95<f64> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
            s,
            (*this).str_.cbegin().__Cr_op_add_isize_const_3e81d((*this).pos_ as isize),
            (*this).str_.cend(),
            rt::zeroed!(allocator<i8>),
        );
        let _s = rt::guard(s);
        let result = stod(s, &raw mut read);
        if read == 0 {
            return __Cr_optional_15d95::<f64>::__Cr_new_nullopt_t_d2055(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(result)
    }

    #[inline]
    pub unsafe fn ReadValue_f32(this: *mut Self) -> __Cr_optional_15d95<f32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
            s,
            (*this).str_.cbegin().__Cr_op_add_isize_const_3e81d((*this).pos_ as isize),
            (*this).str_.cend(),
            rt::zeroed!(allocator<i8>),
        );
        let _s = rt::guard(s);
        let result = stof(s, &raw mut read);
        if read == 0 {
            return __Cr_optional_15d95::<f32>::__Cr_new_nullopt_t_29bda(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        __Cr_optional_15d95::<f32>::__Cr_new_T_389_124fd(result)
    }

    #[inline]
    pub unsafe fn ReadValue_u32(this: *mut Self) -> __Cr_optional_15d95<u32> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
            s,
            (*this).str_.cbegin().__Cr_op_add_isize_const_3e81d((*this).pos_ as isize),
            (*this).str_.cend(),
            rt::zeroed!(allocator<i8>),
        );
        let _s = rt::guard(s);
        let result = stoul(s, &raw mut read, 10) as u32;
        if read == 0 {
            return __Cr_optional_15d95::<u32>::__Cr_new_nullopt_t_2fc9b(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        __Cr_optional_15d95::<u32>::__Cr_new_T_389_124fd(result)
    }

    #[inline]
    pub unsafe fn ReadValue_usize(this: *mut Self) -> __Cr_optional_15d95<usize> {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        rt::local!(s, basic_string<i8>);
        <basic_string<i8>>::ctor___wrap_iter_const_i8_ptr_0(
            s,
            (*this).str_.cbegin().__Cr_op_add_isize_const_3e81d((*this).pos_ as isize),
            (*this).str_.cend(),
            rt::zeroed!(allocator<i8>),
        );
        let _s = rt::guard(s);
        let result = stoull(s, &raw mut read, 10) as usize;
        if read == 0 {
            return __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        __Cr_optional_15d95::<usize>::__Cr_new_T_389_124fd(result)
    }
}

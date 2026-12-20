// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/type-parser.cc, src/compiler/turboshaft/type-parser.h

use crate::lib::__algorithm::unique::{
    unique___wrap_iter_f32_ptr, unique___wrap_iter_f64_ptr, unique___wrap_iter_u32_ptr, unique___wrap_iter_usize_ptr,
};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::optional_usize;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::container_utils::{sort_vector_f32, sort_vector_f64, sort_vector_u32, sort_vector_usize};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::turboshaft::types::{Float32Type, Float64Type, Word32Type, Word64Type};
use crate::src::copies::base::logging::{CmpLEImpl_f32_f32, CmpLEImpl_f64_f64, CmpLEImpl_usize_i32, CmpLTImpl_i32_usize};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_f32_ptr, __wrap_iter_const_f64_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_usize_ptr,
};
use crate::src::copies::lib::__optional::optional::{
    __Cr_optional_Type_50ef7, optional_Float32Type, optional_Float64Type, optional_Word32Type, optional_Word64Type,
    optional_f32, optional_f64, optional_u32, optional_vector_f32, optional_vector_f64, optional_vector_u32,
    optional_vector_usize,
};
use crate::src::copies::lib::__vector::vector::{vector_f32, vector_f64, vector_u32};
use crate::src::zone::zone::Zone;
use crate::third_party::libc__::src::src::string::{stod, stof, stoul, stoull};

impl TypeParser {
    pub unsafe fn ParseType(this: *mut Self) -> __Cr_optional_Type_50ef7 {
        if Self::ConsumeIf(this, &string_view { __data_: c"Word32".as_ptr(), __size_: 6 }) {
            if Self::IsNext(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_2 = rt::room!(optional_Word32Type);
                    {
                        let mut v_1 = rt::room!(__Cr_optional_Type_50ef7);
                        t_2 = Self::ParseSet_Word32Type(this);
                        __Cr_optional_Type_50ef7::ctor_Word32Type_0(&raw mut v_1, &raw mut t_2);
                        v_1
                    }
                };
            }
            if Self::IsNext(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_4 = rt::room!(optional_Word32Type);
                    {
                        let mut v_3 = rt::room!(__Cr_optional_Type_50ef7);
                        t_4 = Self::ParseRange_Word32Type(this);
                        __Cr_optional_Type_50ef7::ctor_Word32Type_0(&raw mut v_3, &raw mut t_4);
                        v_3
                    }
                };
            }
            __Cr_optional_Type_50ef7::new_Word32Type_0(&mut Word32Type::Any())
        } else if Self::ConsumeIf(this, &string_view { __data_: c"Word64".as_ptr(), __size_: 6 }) {
            if Self::IsNext(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_6 = rt::room!(optional_Word64Type);
                    {
                        let mut v_5 = rt::room!(__Cr_optional_Type_50ef7);
                        t_6 = Self::ParseSet_Word64Type(this);
                        __Cr_optional_Type_50ef7::ctor_Word64Type_0(&raw mut v_5, &raw mut t_6);
                        v_5
                    }
                };
            }
            if Self::IsNext(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_8 = rt::room!(optional_Word64Type);
                    {
                        let mut v_7 = rt::room!(__Cr_optional_Type_50ef7);
                        t_8 = Self::ParseRange_Word64Type(this);
                        __Cr_optional_Type_50ef7::ctor_Word64Type_0(&raw mut v_7, &raw mut t_8);
                        v_7
                    }
                };
            }
            __Cr_optional_Type_50ef7::new_Word64Type_0(&mut Word64Type::Any())
        } else if Self::ConsumeIf(this, &string_view { __data_: c"Float32".as_ptr(), __size_: 7 }) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::IsNext(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_10 = rt::room!(optional_Float32Type);
                    {
                        let mut v_9 = rt::room!(__Cr_optional_Type_50ef7);
                        t_10 = Self::ParseSet_Float32Type(this);
                        __Cr_optional_Type_50ef7::ctor_Float32Type_0(&raw mut v_9, &raw mut t_10);
                        v_9
                    }
                };
            }
            if Self::IsNext(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_12 = rt::room!(optional_Float32Type);
                    {
                        let mut v_11 = rt::room!(__Cr_optional_Type_50ef7);
                        t_12 = Self::ParseRange_Float32Type(this);
                        __Cr_optional_Type_50ef7::ctor_Float32Type_0(&raw mut v_11, &raw mut t_12);
                        v_11
                    }
                };
            }
            __Cr_optional_Type_50ef7::new_Float64Type_0(&mut Float64Type::Any(
                Float64Type::kNaN | Float64Type::kMinusZero,
            ))
        } else if Self::ConsumeIf(this, &string_view { __data_: c"Float64".as_ptr(), __size_: 7 }) {
            // TODO(nicohartmann@): Handle NaN.
            if Self::IsNext(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_14 = rt::room!(optional_Float64Type);
                    {
                        let mut v_13 = rt::room!(__Cr_optional_Type_50ef7);
                        t_14 = Self::ParseSet_Float64Type(this);
                        __Cr_optional_Type_50ef7::ctor_Float64Type_0(&raw mut v_13, &raw mut t_14);
                        v_13
                    }
                };
            }
            if Self::IsNext(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
                return {
                    let mut t_16 = rt::room!(optional_Float64Type);
                    {
                        let mut v_15 = rt::room!(__Cr_optional_Type_50ef7);
                        t_16 = Self::ParseRange_Float64Type(this);
                        __Cr_optional_Type_50ef7::ctor_Float64Type_0(&raw mut v_15, &raw mut t_16);
                        v_15
                    }
                };
            }
            __Cr_optional_Type_50ef7::new_Float64Type_0(&mut Float64Type::Any(
                Float64Type::kNaN | Float64Type::kMinusZero,
            ))
        } else {
            __Cr_optional_Type_50ef7::new(nullopt)
        }
    }
}

// TypeParser is used to construct a Type from a string literal.
// It's primary use is the %CheckTurboshaftTypeOf intrinsic, which allows
// mjsunit tests to check the static type of expressions. Typically the string
// has to have the format that Type::ToString() would produce.
//
// Examples: "Word32", "Word64[30, 100]", "Float32{-1.02}", "Float64{3.2, 17.8}"
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeParser {
    pub str_: string_view,
    pub zone_: *mut Zone,
    pub pos_: usize,
}

impl TypeParser {
    #[inline]
    pub unsafe fn new(str_: string_view, zone: *mut Zone) -> Self { Self { str_, zone_: zone, pos_: 0 } }

    #[inline]
    pub unsafe fn Parse(this: *mut Self) -> __Cr_optional_Type_50ef7 {
        let type_ = Self::ParseType(this);
        // Skip trailing whitespace.
        while (*this).pos_ < (*this).str_.length()
            && *(*this).str_.__Cr_op_index_usize_const_fff00((*this).pos_) as u8 == b' '
        {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
        if (*this).pos_ < (*this).str_.length() {
            return __Cr_optional_Type_50ef7::new(nullopt);
        }
        type_
    }

    #[inline]
    pub unsafe fn ParseRange_Float32Type(this: *mut Self) -> optional_Float32Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
            return optional_Float32Type::new(nullopt);
        }
        let mut from = Self::ReadValue_f32(this);
        if !from.to_bool() {
            return optional_Float32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
            return optional_Float32Type::new(nullopt);
        }
        let mut to = Self::ReadValue_f32(this);
        if !to.to_bool() {
            return optional_Float32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"]".as_ptr(), __size_: 1 }) {
            return optional_Float32Type::new(nullopt);
        }
        let _cmp = CmpLEImpl_f32_f32(*optional_f32::op_deref(&raw mut from), *optional_f32::op_deref(&raw mut to));
        rt::check!(_cmp, V8_Fatal, c"*from <= *to");
        optional_Float32Type::new_Float32Type_0(&mut Float32Type::Range(
            *optional_f32::op_deref(&raw mut from),
            *optional_f32::op_deref(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Float64Type(this: *mut Self) -> optional_Float64Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
            return optional_Float64Type::new(nullopt);
        }
        let mut from = Self::ReadValue_f64(this);
        if !from.to_bool() {
            return optional_Float64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
            return optional_Float64Type::new(nullopt);
        }
        let mut to = Self::ReadValue_f64(this);
        if !to.to_bool() {
            return optional_Float64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"]".as_ptr(), __size_: 1 }) {
            return optional_Float64Type::new(nullopt);
        }
        let _cmp = CmpLEImpl_f64_f64(
            *optional_f64::__Cr_op_deref_d173e(&raw mut from),
            *optional_f64::__Cr_op_deref_d173e(&raw mut to),
        );
        rt::check!(_cmp, V8_Fatal, c"*from <= *to");
        optional_Float64Type::new_Float64Type_0(&mut Float64Type::Range(
            *optional_f64::__Cr_op_deref_d173e(&raw mut from),
            *optional_f64::__Cr_op_deref_d173e(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Word32Type(this: *mut Self) -> optional_Word32Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
            return optional_Word32Type::new(nullopt);
        }
        let mut from = Self::ReadValue_u32(this);
        if !from.to_bool() {
            return optional_Word32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
            return optional_Word32Type::new(nullopt);
        }
        let mut to = Self::ReadValue_u32(this);
        if !to.to_bool() {
            return optional_Word32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"]".as_ptr(), __size_: 1 }) {
            return optional_Word32Type::new(nullopt);
        }
        optional_Word32Type::new_Word32Type_0(&mut Word32Type::Range(
            *optional_u32::__Cr_op_deref_7b1ba(&raw mut from),
            *optional_u32::__Cr_op_deref_7b1ba(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseRange_Word64Type(this: *mut Self) -> optional_Word64Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"[".as_ptr(), __size_: 1 }) {
            return optional_Word64Type::new(nullopt);
        }
        let mut from = Self::ReadValue_usize(this);
        if !from.__Cr_to_bool_const_8ddb6() {
            return optional_Word64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
            return optional_Word64Type::new(nullopt);
        }
        let mut to = Self::ReadValue_usize(this);
        if !to.__Cr_to_bool_const_8ddb6() {
            return optional_Word64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"]".as_ptr(), __size_: 1 }) {
            return optional_Word64Type::new(nullopt);
        }
        optional_Word64Type::new_Word64Type_0(&mut Word64Type::Range(
            *optional_usize::__Cr_op_deref_ab5e7(&raw mut from),
            *optional_usize::__Cr_op_deref_ab5e7(&raw mut to),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Float32Type(this: *mut Self) -> optional_Float32Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
            return optional_Float32Type::new(nullopt);
        }
        let mut elements = rt::room!(optional_vector_f32);
        Self::ParseSetElements_f32(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !optional_vector_f32::to_bool(&raw const elements) {
            return optional_Float32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            return optional_Float32Type::new(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(0, vector_f32::size(optional_vector_f32::op_arrow(&raw mut elements)));
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_f32::size(optional_vector_f32::op_arrow(&raw mut elements)),
            Float32Type::kMaxSetSize,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        optional_Float32Type::new_Float32Type_0(&mut Float32Type::Set(
            optional_vector_f32::op_deref(&raw mut elements),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Float64Type(this: *mut Self) -> optional_Float64Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
            return optional_Float64Type::new(nullopt);
        }
        let mut elements = rt::room!(optional_vector_f64);
        Self::ParseSetElements_f64(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !optional_vector_f64::to_bool(&raw const elements) {
            return optional_Float64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            return optional_Float64Type::new(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(0, vector_f64::size(optional_vector_f64::op_arrow(&raw mut elements)));
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_f64::size(optional_vector_f64::op_arrow(&raw mut elements)),
            Float64Type::kMaxSetSize,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        optional_Float64Type::new_Float64Type_0(&mut Float64Type::Set(
            optional_vector_f64::op_deref(&raw mut elements),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Word32Type(this: *mut Self) -> optional_Word32Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
            return optional_Word32Type::new(nullopt);
        }
        let mut elements = rt::room!(optional_vector_u32);
        Self::ParseSetElements_u32(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !optional_vector_u32::to_bool(&raw const elements) {
            return optional_Word32Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            return optional_Word32Type::new(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(0, vector_u32::size(optional_vector_u32::op_arrow(&raw mut elements)));
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_u32::size(optional_vector_u32::op_arrow(&raw mut elements)),
            Word32Type::kMaxSetSize,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        optional_Word32Type::new_Word32Type_0(&mut Word32Type::Set(
            optional_vector_u32::__Cr_op_deref_c8429(&raw mut elements),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSet_Word64Type(this: *mut Self) -> optional_Word64Type {
        if !Self::ConsumeIf(this, &string_view { __data_: c"{".as_ptr(), __size_: 1 }) {
            return optional_Word64Type::new(nullopt);
        }
        let mut elements = rt::room!(optional_vector_usize);
        Self::ParseSetElements_usize(&raw mut elements, this);
        let _elements = rt::guard(&raw mut elements);
        if !optional_vector_usize::to_bool(&raw const elements) {
            return optional_Word64Type::new(nullopt);
        }
        if !Self::ConsumeIf(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            return optional_Word64Type::new(nullopt);
        }
        let _cmp = CmpLTImpl_i32_usize(
            0,
            vector_usize::__Cr_size_const_9a6d6(optional_vector_usize::op_arrow(&raw mut elements)),
        );
        rt::check!(_cmp, V8_Fatal, c"0 < elements->size()");
        let _cmp = CmpLEImpl_usize_i32(
            vector_usize::__Cr_size_const_9a6d6(optional_vector_usize::op_arrow(&raw mut elements)),
            Word64Type::kMaxSetSize,
        );
        rt::check!(_cmp, V8_Fatal, c"elements->size() <= T::kMaxSetSize");
        optional_Word64Type::new_Word64Type_0(&mut Word64Type::Set(
            optional_vector_usize::op_deref(&raw mut elements),
            (*this).zone_,
        ))
    }

    #[inline]
    pub unsafe fn ParseSetElements_f64(ret: *mut optional_vector_f64, this: *mut Self) {
        let mut elements = vector_f64::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            *ret = optional_vector_f64::new_vector_f64_0(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_f64(this);
            if !element_opt.to_bool() {
                *ret = optional_vector_f64::new(nullopt);
                return;
            }
            vector_f64::__Cr_push_back_f64_ref_f83ad(
                &raw mut elements,
                optional_f64::__Cr_op_deref_d173e(&raw mut element_opt),
            );
            if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
                break;
            }
            if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
                *ret = optional_vector_f64::new(nullopt);
                return;
            }
        }
        sort_vector_f64(&raw mut elements);
        vector_f64::erase(
            &raw mut elements,
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(unique___wrap_iter_f64_ptr(
                vector_f64::begin(&raw mut elements),
                vector_f64::end(&raw mut elements),
            )),
            __wrap_iter_const_f64_ptr::new_f64_ptr_0(vector_f64::end(&raw mut elements)),
        );
        *ret = optional_vector_f64::new_vector_f64_0(&raw mut elements);
    }

    #[inline]
    pub unsafe fn ParseSetElements_f32(ret: *mut optional_vector_f32, this: *mut Self) {
        let mut elements = vector_f32::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            *ret = optional_vector_f32::new_vector_f32_0(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_f32(this);
            if !element_opt.to_bool() {
                *ret = optional_vector_f32::new(nullopt);
                return;
            }
            vector_f32::__Cr_push_back_f32_ref_ec9fc(&raw mut elements, optional_f32::op_deref(&raw mut element_opt));
            if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
                break;
            }
            if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
                *ret = optional_vector_f32::new(nullopt);
                return;
            }
        }
        sort_vector_f32(&raw mut elements);
        vector_f32::erase(
            &raw mut elements,
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(unique___wrap_iter_f32_ptr(
                vector_f32::begin(&raw mut elements),
                vector_f32::end(&raw mut elements),
            )),
            __wrap_iter_const_f32_ptr::new_f32_ptr_0(vector_f32::end(&raw mut elements)),
        );
        *ret = optional_vector_f32::new_vector_f32_0(&raw mut elements);
    }

    #[inline]
    pub unsafe fn ParseSetElements_u32(ret: *mut optional_vector_u32, this: *mut Self) {
        let mut elements = vector_u32::new();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            *ret = optional_vector_u32::new_vector_u32_0(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_u32(this);
            if !element_opt.to_bool() {
                *ret = optional_vector_u32::new(nullopt);
                return;
            }
            vector_u32::__Cr_push_back_u32_ref_333f9(
                &raw mut elements,
                optional_u32::__Cr_op_deref_7b1ba(&raw mut element_opt),
            );
            if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
                break;
            }
            if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
                *ret = optional_vector_u32::new(nullopt);
                return;
            }
        }
        sort_vector_u32(&raw mut elements);
        vector_u32::erase(
            &raw mut elements,
            __wrap_iter_const_u32_ptr::new_u32_ptr_0(unique___wrap_iter_u32_ptr(
                vector_u32::begin(&raw mut elements),
                vector_u32::end(&raw mut elements),
            )),
            __wrap_iter_const_u32_ptr::new_u32_ptr_0(vector_u32::end(&raw mut elements)),
        );
        *ret = optional_vector_u32::new_vector_u32_0(&raw mut elements);
    }

    #[inline]
    pub unsafe fn ParseSetElements_usize(ret: *mut optional_vector_usize, this: *mut Self) {
        let mut elements = vector_usize::__Cr_new_ed013();
        let _elements = rt::guard(&raw mut elements);
        if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
            *ret = optional_vector_usize::new_vector_usize_0(&raw mut elements);
            return;
        }
        loop {
            let mut element_opt = Self::ReadValue_usize(this);
            if !element_opt.__Cr_to_bool_const_8ddb6() {
                *ret = optional_vector_usize::new(nullopt);
                return;
            }
            vector_usize::__Cr_push_back_usize_ref_dd770(
                &raw mut elements,
                optional_usize::__Cr_op_deref_ab5e7(&raw mut element_opt),
            );
            if Self::IsNext(this, &string_view { __data_: c"}".as_ptr(), __size_: 1 }) {
                break;
            }
            if !Self::ConsumeIf(this, &string_view { __data_: c",".as_ptr(), __size_: 1 }) {
                *ret = optional_vector_usize::new(nullopt);
                return;
            }
        }
        sort_vector_usize(&raw mut elements);
        vector_usize::erase___wrap_iter_const_usize_ptr(
            &raw mut elements,
            __wrap_iter_const_usize_ptr::new_usize_ptr_0(unique___wrap_iter_usize_ptr(
                vector_usize::__Cr_begin_0d1a4(&raw mut elements),
                vector_usize::__Cr_end_cc3a1(&raw mut elements),
            )),
            __wrap_iter_const_usize_ptr::new_usize_ptr_0(vector_usize::__Cr_end_cc3a1(&raw mut elements)),
        );
        *ret = optional_vector_usize::new_vector_usize_0(&raw mut elements);
    }

    #[inline]
    pub unsafe fn ConsumeIf(this: *mut Self, prefix: *const string_view) -> bool {
        if Self::IsNext(this, prefix) {
            (*this).pos_ = (*this).pos_.wrapping_add((*prefix).length());
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn IsNext(this: *mut Self, prefix: *const string_view) -> bool {
        // Skip leading whitespace.
        while (*this).pos_ < (*this).str_.length()
            && *(*this).str_.__Cr_op_index_usize_const_fff00((*this).pos_) as u8 == b' '
        {
            (*this).pos_ = (*this).pos_.wrapping_add(1);
        }
        if (*this).pos_ >= (*this).str_.length() {
            return false;
        }
        let remaining_length: usize = (*this).str_.length().wrapping_sub((*this).pos_);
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
    pub unsafe fn ReadValue_f64(this: *mut Self) -> optional_f64 {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        let mut s = rt::room!(string);
        string::ctor___wrap_iter_const_i8_ptr_0(
            &raw mut s,
            (*this).str_.__Cr_cbegin_const_099d7().op_add((*this).pos_ as isize),
            (*this).str_.__Cr_cend_const_5fcbd(),
            rt::zeroed!(allocator_i8),
        );
        let _s = rt::guard(&raw mut s);
        let result: f64 = stod(&raw const s, &raw mut read);
        if read == 0 {
            return optional_f64::new_nullopt_t(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        optional_f64::new_f64_0(result)
    }

    #[inline]
    pub unsafe fn ReadValue_f32(this: *mut Self) -> optional_f32 {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        let mut s = rt::room!(string);
        string::ctor___wrap_iter_const_i8_ptr_0(
            &raw mut s,
            (*this).str_.__Cr_cbegin_const_099d7().op_add((*this).pos_ as isize),
            (*this).str_.__Cr_cend_const_5fcbd(),
            rt::zeroed!(allocator_i8),
        );
        let _s = rt::guard(&raw mut s);
        let result: f32 = stof(&raw const s, &raw mut read);
        if read == 0 {
            return optional_f32::new_nullopt_t(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        optional_f32::new_f32_0(result)
    }

    #[inline]
    pub unsafe fn ReadValue_u32(this: *mut Self) -> optional_u32 {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        let mut s = rt::room!(string);
        string::ctor___wrap_iter_const_i8_ptr_0(
            &raw mut s,
            (*this).str_.__Cr_cbegin_const_099d7().op_add((*this).pos_ as isize),
            (*this).str_.__Cr_cend_const_5fcbd(),
            rt::zeroed!(allocator_i8),
        );
        let _s = rt::guard(&raw mut s);
        let result: u32 = stoul(&raw const s, &raw mut read, 10) as u32;
        if read == 0 {
            return optional_u32::new_nullopt_t(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        optional_u32::new_u32_0(result)
    }

    #[inline]
    pub unsafe fn ReadValue_usize(this: *mut Self) -> optional_usize {
        let mut read: usize = 0;
        // TODO(nicohartmann@): Ideally we want to avoid this string construction
        // (e.g. using std::from_chars).
        let mut s = rt::room!(string);
        string::ctor___wrap_iter_const_i8_ptr_0(
            &raw mut s,
            (*this).str_.__Cr_cbegin_const_099d7().op_add((*this).pos_ as isize),
            (*this).str_.__Cr_cend_const_5fcbd(),
            rt::zeroed!(allocator_i8),
        );
        let _s = rt::guard(&raw mut s);
        let result: usize = stoull(&raw const s, &raw mut read, 10) as usize;
        if read == 0 {
            return optional_usize::__Cr_new_nullopt_t_5a8fc(nullopt);
        }
        (*this).pos_ = (*this).pos_.wrapping_add(read);
        optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(result)
    }
}

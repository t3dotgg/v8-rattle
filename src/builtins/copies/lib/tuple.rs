// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/tuple

use crate::lib::__utility::integer_sequence::{__integer_sequence_usize_0_1, integer_sequence_usize_0};
use crate::lib::tuple::{__forward_args, tuple};
use crate::src::builtins::copies::lib::__type_traits::invoke::{
    __invoke_Lambda, __invoke_Lambda_0846, __invoke_Lambda_ConstOrV_Float64_f64_ref,
    __invoke_Lambda_ConstOrV_Word32_u32_ref, __invoke_Lambda_V_BigInt_ref, __invoke_Lambda_V_Boolean_ref,
    __invoke_Lambda_V_Number_ref, __invoke_Lambda_V_Object_ref, __invoke_Lambda_V_String__ref,
};
use crate::src::builtins::copies::lib::__type_traits::type_list::{
    __type_list_TNode_JSAny_TNode_Map, __type_list_TNode_JSAny_d5a9,
};
use crate::src::builtins::copies::lib::__utility::pair::{
    pair_2c20, pair_TNode_JSArray_1f9d, pair_TNode_Object_TNode_Boolean, pair_TNode_Object_TNode_Object,
    pair_TNode_RawPtrT_TNode_BoolT, pair_a0c8,
};
use crate::src::builtins::copies::src::codegen::tnode::{TNode_OrderedHashMap, TNode_OrderedHashSet};
use crate::src::builtins::copies::src::compiler::code_assembler::{
    TypedCodeAssemblerVariable_FixedArrayBase, TypedCodeAssemblerVariable_JSArray,
};
use crate::src::builtins::copies::src::compiler::turboshaft::assembler::{
    ResolveAll_2120_Lambda, ResolveAll_31b9_Lambda, ResolveAll_431d_Lambda, ResolveAll_506a_Lambda,
    ResolveAll_b3c6_Lambda, ResolveAll_be5b_Lambda, ResolveAll_c8e1_Lambda, ResolveAll_cd98_Lambda,
    ResolveAll_e7d1_Lambda,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::tnode::{
    TNode_BoolT, TNode_Boolean, TNode_FixedArrayBase, TNode_IntPtrT, TNode_JSAny, TNode_JSArray, TNode_Map,
    TNode_Object, TNode_RawPtrT,
};
use crate::src::compiler::turboshaft::index::{V_BigInt, V_Number, V_Object};
use crate::src::copies::lib::__utility::integer_sequence::{__integer_sequence_usize_0_1_2, integer_sequence_usize};
use crate::src::copies::lib::tuple::{
    __swallow_i32_i32, __swallow_i32_i32_i32, __tuple_impl_0f69, __tuple_impl_664a, __tuple_leaf_0_InstanceType_0,
    __tuple_leaf_0_V_Object_0, __tuple_leaf_1_Label_ptr_0, __tuple_leaf_1_TNode_Object_ref_0,
    __tuple_leaf_2_Distance_0, get_0_ConstOrV_Float64_f64, get_0_ConstOrV_Word32_u32, get_0_V_BigInt, get_0_V_Boolean,
    get_0_V_Number, get_0_V_Object, get_0_V_String_, get_0_V_Union_HeapNumber_Undefined, tuple_ConstOrV_Float64_f64,
    tuple_ConstOrV_Word32_u32, tuple_InstanceType_Label_ptr_Distance, tuple_V_BigInt, tuple_V_Boolean, tuple_V_Float64,
    tuple_V_Number, tuple_V_Object, tuple_V_String_, tuple_V_Union_HeapNumber_Undefined, tuple_V_Word32,
};
use crate::src::objects::instance_type::InstanceType;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_JSArray_ref_0 {
    pub __value_: *mut TNode_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_Object_ref_0 {
    pub __value_: *mut TNode_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_OrderedHashMap_ref_0 {
    pub __value_: *mut TNode_OrderedHashMap,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_OrderedHashSet_ref_0 {
    pub __value_: *mut TNode_OrderedHashSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_RawPtrT_ref_0 {
    pub __value_: *mut TNode_RawPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_JSAny_ref_0 {
    pub __value_: *mut TNode_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_TNode_JSAny_0 {
    pub __value_: TNode_JSAny,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_0_e498 {
    pub __value_: *mut TypedCodeAssemblerVariable_JSArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_BoolT_ref_0 {
    pub __value_: *mut TNode_BoolT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_Boolean_ref_0 {
    pub __value_: *mut TNode_Boolean,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_FixedArrayBase_ref_0 {
    pub __value_: *mut TNode_FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_IntPtrT_ref_0 {
    pub __value_: *mut TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_IntPtrT_0 {
    pub __value_: TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_Map_ref_0 {
    pub __value_: *mut TNode_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_TNode_Map_0 {
    pub __value_: TNode_Map,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_1_967a {
    pub __value_: *mut TypedCodeAssemblerVariable_FixedArrayBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_TNode_IntPtrT_ref_0 {
    pub __value_: *mut TNode_IntPtrT,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_leaf_2_TNode_IntPtrT_0 {
    pub __value_: TNode_IntPtrT,
}

impl __tuple_leaf_0_InstanceType_0 {
    #[inline]
    pub unsafe fn new_InstanceType_0(__t: InstanceType) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_JSArray_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_JSArray_ref_0(__t: *mut TNode_JSArray) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_Object_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_0(__t: *mut TNode_Object) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_OrderedHashMap_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_OrderedHashMap_ref_0(__t: *mut TNode_OrderedHashMap) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_OrderedHashSet_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_OrderedHashSet_ref_0(__t: *mut TNode_OrderedHashSet) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_RawPtrT_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_RawPtrT_ref_0(__t: *mut TNode_RawPtrT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_JSAny_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_0(__t: *mut TNode_JSAny) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_JSAny_0 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_0(__t: TNode_JSAny) -> Self { Self { __value_: __t } }

    #[inline]
    pub unsafe fn new_TNode_JSAny_0(__t: TNode_JSAny) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_e498 {
    #[inline]
    pub unsafe fn new_b6c6(__t: *mut TypedCodeAssemblerVariable_JSArray) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_V_Object_0 {
    #[inline]
    pub unsafe fn new_V_BigInt_0(__t: V_BigInt) -> Self { Self { __value_: V_Object::new_BigInt(__t) } }

    #[inline]
    pub unsafe fn new_V_Number_ref_0(__t: V_Number) -> Self { Self { __value_: V_Object::new_Number(__t) } }
}

impl __tuple_leaf_1_TNode_BoolT_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_BoolT_ref_0(__t: *mut TNode_BoolT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_Boolean_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_Boolean_ref_0(__t: *mut TNode_Boolean) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_FixedArrayBase_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_FixedArrayBase_ref_0(__t: *mut TNode_FixedArrayBase) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_IntPtrT_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_IntPtrT_ref_0(__t: *mut TNode_IntPtrT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_IntPtrT_0 {
    #[inline]
    pub unsafe fn new_TNode_IntPtrT_0(__t: TNode_IntPtrT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_Map_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_Map_ref_0(__t: *mut TNode_Map) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_TNode_Map_0 {
    #[inline]
    pub unsafe fn new_TNode_Map_0(__t: TNode_Map) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_1_967a {
    #[inline]
    pub unsafe fn new_074d(__t: *mut TypedCodeAssemblerVariable_FixedArrayBase) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_2_Distance_0 {
    #[inline]
    pub unsafe fn new_Distance_0(__t: Label_Distance) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_2_TNode_IntPtrT_ref_0 {
    #[inline]
    pub unsafe fn new_TNode_IntPtrT_ref_0(__t: *mut TNode_IntPtrT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_2_TNode_IntPtrT_0 {
    #[inline]
    pub unsafe fn new_TNode_IntPtrT_0(__t: TNode_IntPtrT) -> Self { Self { __value_: __t } }
}

impl __tuple_leaf_0_TNode_JSArray_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_JSArray { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_Object_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_Object { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_OrderedHashMap_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_OrderedHashMap { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_OrderedHashSet_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_OrderedHashSet { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_RawPtrT_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_RawPtrT { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_JSAny_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_JSAny { (*this).__value_ }
}

impl __tuple_leaf_0_TNode_JSAny_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_JSAny { &raw mut (*this).__value_ }
}

impl __tuple_leaf_0_e498 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TypedCodeAssemblerVariable_JSArray { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_BoolT_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_BoolT { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_Boolean_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_Boolean { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_FixedArrayBase_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_FixedArrayBase { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_IntPtrT_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_IntPtrT { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_IntPtrT_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_IntPtrT { &raw mut (*this).__value_ }
}

impl __tuple_leaf_1_TNode_Map_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_Map { (*this).__value_ }
}

impl __tuple_leaf_1_TNode_Map_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_Map { &raw mut (*this).__value_ }
}

impl __tuple_leaf_1_967a {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TypedCodeAssemblerVariable_FixedArrayBase { (*this).__value_ }
}

impl __tuple_leaf_2_TNode_IntPtrT_ref_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_IntPtrT { (*this).__value_ }
}

impl __tuple_leaf_2_TNode_IntPtrT_0 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut TNode_IntPtrT { &raw mut (*this).__value_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_969e {
    pub base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0,
    pub base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0,
    pub base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_6196 {
    pub base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0,
    pub base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0,
    pub base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_f826 {
    pub base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0,
    pub base___tuple_leaf_1_TNode_IntPtrT_0: __tuple_leaf_1_TNode_IntPtrT_0,
    pub base___tuple_leaf_2_TNode_IntPtrT_0: __tuple_leaf_2_TNode_IntPtrT_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_934a {
    pub base___tuple_leaf_0_TNode_JSArray_ref_0: __tuple_leaf_0_TNode_JSArray_ref_0,
    pub base___tuple_leaf_1_TNode_FixedArrayBase_ref_0: __tuple_leaf_1_TNode_FixedArrayBase_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_094d {
    pub base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0,
    pub base___tuple_leaf_1_TNode_Boolean_ref_0: __tuple_leaf_1_TNode_Boolean_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_dda1 {
    pub base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0,
    pub base___tuple_leaf_1_TNode_Object_ref_0: __tuple_leaf_1_TNode_Object_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_6704 {
    pub base___tuple_leaf_0_TNode_OrderedHashMap_ref_0: __tuple_leaf_0_TNode_OrderedHashMap_ref_0,
    pub base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_6e8f {
    pub base___tuple_leaf_0_TNode_OrderedHashSet_ref_0: __tuple_leaf_0_TNode_OrderedHashSet_ref_0,
    pub base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_a653 {
    pub base___tuple_leaf_0_TNode_RawPtrT_ref_0: __tuple_leaf_0_TNode_RawPtrT_ref_0,
    pub base___tuple_leaf_1_TNode_BoolT_ref_0: __tuple_leaf_1_TNode_BoolT_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_8653 {
    pub base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0,
    pub base___tuple_leaf_1_TNode_Map_ref_0: __tuple_leaf_1_TNode_Map_ref_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_887f {
    pub base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0,
    pub base___tuple_leaf_1_TNode_Map_0: __tuple_leaf_1_TNode_Map_0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __tuple_impl_a4af {
    pub base___tuple_leaf_0_e498: __tuple_leaf_0_e498,
    pub base___tuple_leaf_1_967a: __tuple_leaf_1_967a,
}

impl __tuple_impl_664a {
    #[inline]
    pub unsafe fn new_InstanceType_Label_ptr_Distance(
        p1: __forward_args,
        __args: InstanceType,
        __args_3: *mut Label,
        __args_4: Label_Distance,
    ) -> Self {
        Self {
            base___tuple_leaf_0_InstanceType_0: __tuple_leaf_0_InstanceType_0::new_InstanceType_0(__args),
            base___tuple_leaf_1_Label_ptr_0: __tuple_leaf_1_Label_ptr_0::new_Label_ptr_0(__args_3),
            base___tuple_leaf_2_Distance_0: __tuple_leaf_2_Distance_0::new_Distance_0(__args_4),
        }
    }
}

impl __tuple_impl_969e {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_e9e5(
        p1: __forward_args,
        __args: *mut TNode_Object,
        __args_3: *mut TNode_IntPtrT,
        __args_4: *mut TNode_IntPtrT,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::new_TNode_Object_ref_0(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_3,
            ),
            base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_4,
            ),
        }
    }
}

impl __tuple_impl_6196 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_aabc(
        p1: __forward_args,
        __args: *mut TNode_JSAny,
        __args_3: *mut TNode_IntPtrT,
        __args_4: *mut TNode_IntPtrT,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0::new_TNode_JSAny_ref_0(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_3,
            ),
            base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_4,
            ),
        }
    }
}

impl __tuple_impl_f826 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_1a35(
        p1: __forward_args,
        __args: TNode_JSAny,
        __args_3: TNode_IntPtrT,
        __args_4: TNode_IntPtrT,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0::new_TNode_JSAny_ref_0(__args),
            base___tuple_leaf_1_TNode_IntPtrT_0: __tuple_leaf_1_TNode_IntPtrT_0::new_TNode_IntPtrT_0(__args_3),
            base___tuple_leaf_2_TNode_IntPtrT_0: __tuple_leaf_2_TNode_IntPtrT_0::new_TNode_IntPtrT_0(__args_4),
        }
    }
}

impl __tuple_impl_934a {
    #[inline]
    pub unsafe fn new_783f(
        p1: __forward_args,
        __args: *mut TNode_JSArray,
        __args_3: *mut TNode_FixedArrayBase,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSArray_ref_0: __tuple_leaf_0_TNode_JSArray_ref_0::new_TNode_JSArray_ref_0(
                __args,
            ),
            base___tuple_leaf_1_TNode_FixedArrayBase_ref_0:
                __tuple_leaf_1_TNode_FixedArrayBase_ref_0::new_TNode_FixedArrayBase_ref_0(__args_3),
        }
    }
}

impl __tuple_impl_094d {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_e7d8(
        p1: __forward_args,
        __args: *mut TNode_Object,
        __args_3: *mut TNode_Boolean,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::new_TNode_Object_ref_0(__args),
            base___tuple_leaf_1_TNode_Boolean_ref_0: __tuple_leaf_1_TNode_Boolean_ref_0::new_TNode_Boolean_ref_0(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl_dda1 {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_1d83(
        p1: __forward_args,
        __args: *mut TNode_Object,
        __args_3: *mut TNode_Object,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::new_TNode_Object_ref_0(__args),
            base___tuple_leaf_1_TNode_Object_ref_0: __tuple_leaf_1_TNode_Object_ref_0::new_TNode_Object_ref_0(__args_3),
        }
    }
}

impl __tuple_impl_6704 {
    #[inline]
    pub unsafe fn new_df4a(
        p1: __forward_args,
        __args: *mut TNode_OrderedHashMap,
        __args_3: *mut TNode_IntPtrT,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_OrderedHashMap_ref_0:
                __tuple_leaf_0_TNode_OrderedHashMap_ref_0::new_TNode_OrderedHashMap_ref_0(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl_6e8f {
    #[inline]
    pub unsafe fn new_7fe5(
        p1: __forward_args,
        __args: *mut TNode_OrderedHashSet,
        __args_3: *mut TNode_IntPtrT,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_OrderedHashSet_ref_0:
                __tuple_leaf_0_TNode_OrderedHashSet_ref_0::new_TNode_OrderedHashSet_ref_0(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::new_TNode_IntPtrT_ref_0(
                __args_3,
            ),
        }
    }
}

impl __tuple_impl_a653 {
    #[inline]
    pub unsafe fn new_9210(p1: __forward_args, __args: *mut TNode_RawPtrT, __args_3: *mut TNode_BoolT) -> Self {
        Self {
            base___tuple_leaf_0_TNode_RawPtrT_ref_0: __tuple_leaf_0_TNode_RawPtrT_ref_0::new_TNode_RawPtrT_ref_0(
                __args,
            ),
            base___tuple_leaf_1_TNode_BoolT_ref_0: __tuple_leaf_1_TNode_BoolT_ref_0::new_TNode_BoolT_ref_0(__args_3),
        }
    }
}

impl __tuple_impl_8653 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_TNode_Map_ref(
        p1: __forward_args,
        __args: *mut TNode_JSAny,
        __args_3: *mut TNode_Map,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0::new_TNode_JSAny_ref_0(__args),
            base___tuple_leaf_1_TNode_Map_ref_0: __tuple_leaf_1_TNode_Map_ref_0::new_TNode_Map_ref_0(__args_3),
        }
    }
}

impl __tuple_impl_887f {
    #[inline]
    pub unsafe fn new_TNode_JSAny_TNode_Map(p1: __forward_args, __args: TNode_JSAny, __args_3: TNode_Map) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0::new_TNode_JSAny_0(__args),
            base___tuple_leaf_1_TNode_Map_0: __tuple_leaf_1_TNode_Map_0::new_TNode_Map_0(__args_3),
        }
    }
}

impl __tuple_impl_a4af {
    #[inline]
    pub unsafe fn new_3164(
        p1: __forward_args,
        __args: *mut TypedCodeAssemblerVariable_JSArray,
        __args_3: *mut TypedCodeAssemblerVariable_FixedArrayBase,
    ) -> Self {
        Self {
            base___tuple_leaf_0_e498: __tuple_leaf_0_e498::new_b6c6(__args),
            base___tuple_leaf_1_967a: __tuple_leaf_1_967a::new_074d(__args_3),
        }
    }
}

impl __tuple_impl_0f69 {
    #[inline]
    pub unsafe fn new_V_BigInt(p1: __forward_args, __args: V_BigInt) -> Self {
        Self { base: __tuple_leaf_0_V_Object_0::new_V_BigInt_0(__args) }
    }

    #[inline]
    pub unsafe fn new_V_Number_ref(p1: __forward_args, __args: V_Number) -> Self {
        Self { base: __tuple_leaf_0_V_Object_0::new_V_Number_ref_0(__args) }
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign_abf8(
    __dest: *mut tuple_TNode_Object_ref_472e,
    __source: *mut tuple_TNode_JSAny_92e7,
    p3: __type_list_TNode_JSAny_d5a9,
    p4: __integer_sequence_usize_0_1_2,
) {
    *get_0_1530(__dest) = TNode_Object::new_JSAny(*get_0_TNode_JSAny_4751(__source));
    __swallow_i32_i32_i32(
        &mut 0,
        &mut {
            *get_1_c7ad(__dest) = *get_1_TNode_JSAny_a9ad(__source);
            0
        },
        &mut {
            *get_2_44d6(__dest) = *get_2_TNode_JSAny_0c2d(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_7ea1(
    __dest: *mut tuple_TNode_JSAny_ref_9775,
    __source: *mut tuple_TNode_JSAny_92e7,
    p3: __type_list_TNode_JSAny_d5a9,
    p4: __integer_sequence_usize_0_1_2,
) {
    *get_0_68b3(__dest) = *get_0_TNode_JSAny_4751(__source);
    __swallow_i32_i32_i32(
        &mut 0,
        &mut {
            *get_1_fef8(__dest) = *get_1_TNode_JSAny_a9ad(__source);
            0
        },
        &mut {
            *get_2_55b4(__dest) = *get_2_TNode_JSAny_0c2d(__source);
            0
        },
    );
}

#[inline]
pub unsafe fn __memberwise_forward_assign_4eb7(
    __dest: *mut tuple_TNode_JSAny_ref_TNode_Map_ref,
    __source: *mut tuple_TNode_JSAny_TNode_Map,
    p3: __type_list_TNode_JSAny_TNode_Map,
    p4: __integer_sequence_usize_0_1,
) {
    *get_0_TNode_JSAny_ref_TNode_Map_ref(__dest) = *get_0_TNode_JSAny_TNode_Map(__source);
    __swallow_i32_i32(&mut 0, &mut {
        *get_1_TNode_JSAny_ref_TNode_Map_ref(__dest) = *get_1_TNode_JSAny_TNode_Map(__source);
        0
    });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_d86c {
    pub __base_: __tuple_impl_934a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_Object_ref_d666 {
    pub __base_: __tuple_impl_094d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_Object_ref_472e {
    pub __base_: __tuple_impl_969e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_Object_ref_0e94 {
    pub __base_: __tuple_impl_dda1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_6058 {
    pub __base_: __tuple_impl_6704,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_a65e {
    pub __base_: __tuple_impl_6e8f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_19fe {
    pub __base_: __tuple_impl_a653,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_JSAny_ref_9775 {
    pub __base_: __tuple_impl_6196,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_JSAny_ref_TNode_Map_ref {
    pub __base_: __tuple_impl_8653,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_JSAny_92e7 {
    pub __base_: __tuple_impl_f826,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_TNode_JSAny_TNode_Map {
    pub __base_: __tuple_impl_887f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct tuple_9a6d {
    pub __base_: __tuple_impl_a4af,
}

impl tuple_d86c {
    // tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_JSArray, __t_2: *mut TNode_FixedArrayBase) -> Self {
        Self { __base_: __tuple_impl_934a::new_783f(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_TNode_Object_ref_d666 {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_Object, __t_2: *mut TNode_Boolean) -> Self {
        Self { __base_: __tuple_impl_094d::new_TNode_Object_ref_e7d8(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_TNode_Object_ref_472e {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_Object, __t_2: *mut TNode_IntPtrT, __t_3: *mut TNode_IntPtrT) -> Self {
        Self { __base_: __tuple_impl_969e::new_TNode_Object_ref_e9e5(__forward_args { _empty: 0 }, __t, __t_2, __t_3) }
    }
}

impl tuple_TNode_Object_ref_0e94 {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_Object, __t_2: *mut TNode_Object) -> Self {
        Self { __base_: __tuple_impl_dda1::new_TNode_Object_ref_1d83(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_6058 {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_OrderedHashMap, __t_2: *mut TNode_IntPtrT) -> Self {
        Self { __base_: __tuple_impl_6704::new_df4a(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_a65e {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_OrderedHashSet, __t_2: *mut TNode_IntPtrT) -> Self {
        Self { __base_: __tuple_impl_6e8f::new_7fe5(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_19fe {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_RawPtrT, __t_2: *mut TNode_BoolT) -> Self {
        Self { __base_: __tuple_impl_a653::new_9210(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_TNode_JSAny_ref_9775 {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_JSAny, __t_2: *mut TNode_IntPtrT, __t_3: *mut TNode_IntPtrT) -> Self {
        Self { __base_: __tuple_impl_6196::new_TNode_JSAny_ref_aabc(__forward_args { _empty: 0 }, __t, __t_2, __t_3) }
    }
}

impl tuple_TNode_JSAny_ref_TNode_Map_ref {
    #[inline]
    pub unsafe fn new__And_0(__t: *mut TNode_JSAny, __t_2: *mut TNode_Map) -> Self {
        Self { __base_: __tuple_impl_8653::new_TNode_JSAny_ref_TNode_Map_ref(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_9a6d {
    #[inline]
    pub unsafe fn new__And_0(
        __t: *mut TypedCodeAssemblerVariable_JSArray,
        __t_2: *mut TypedCodeAssemblerVariable_FixedArrayBase,
    ) -> Self {
        Self { __base_: __tuple_impl_a4af::new_3164(__forward_args { _empty: 0 }, __t, __t_2) }
    }
}

impl tuple_InstanceType_Label_ptr_Distance {
    #[inline]
    pub unsafe fn new_InstanceType_05d7(__u: InstanceType, __u_2: *mut Label, __u_3: Label_Distance) -> Self {
        Self {
            __base_: __tuple_impl_664a::new_InstanceType_Label_ptr_Distance(
                __forward_args { _empty: 0 },
                __u,
                __u_2,
                __u_3,
            ),
        }
    }
}

impl tuple_TNode_JSAny_92e7 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_f92a(__u: TNode_JSAny, __u_2: TNode_IntPtrT, __u_3: TNode_IntPtrT) -> Self {
        Self { __base_: __tuple_impl_f826::new_TNode_JSAny_ref_1a35(__forward_args { _empty: 0 }, __u, __u_2, __u_3) }
    }
}

impl tuple_TNode_JSAny_TNode_Map {
    #[inline]
    pub unsafe fn new_TNode_JSAny_TNode_Map_0(__u: TNode_JSAny, __u_2: TNode_Map) -> Self {
        Self { __base_: __tuple_impl_887f::new_TNode_JSAny_TNode_Map(__forward_args { _empty: 0 }, __u, __u_2) }
    }
}

impl tuple_V_Object {
    #[inline]
    pub unsafe fn new_V_BigInt_0(__u: V_BigInt) -> Self {
        Self { __base_: __tuple_impl_0f69::new_V_BigInt(__forward_args { _empty: 0 }, __u) }
    }

    #[inline]
    pub unsafe fn new_V_Number_ref_0(__u: V_Number) -> Self {
        Self { __base_: __tuple_impl_0f69::new_V_Number_ref(__forward_args { _empty: 0 }, __u) }
    }
}

impl tuple_TNode_Object_ref_472e {
    #[inline]
    pub unsafe fn op_assign_TNode_JSAny_845c(this: *mut Self, __tuple: *mut tuple_TNode_JSAny_92e7) -> *mut Self {
        __memberwise_forward_assign_abf8(
            this,
            __tuple,
            rt::zeroed!(__type_list_TNode_JSAny_d5a9),
            rt::zeroed!(__integer_sequence_usize_0_1_2),
        );
        this
    }
}

impl tuple_TNode_JSAny_ref_9775 {
    #[inline]
    pub unsafe fn op_assign_TNode_JSAny_9a46(this: *mut Self, __tuple: *mut tuple_TNode_JSAny_92e7) -> *mut Self {
        __memberwise_forward_assign_7ea1(
            this,
            __tuple,
            rt::zeroed!(__type_list_TNode_JSAny_d5a9),
            rt::zeroed!(__integer_sequence_usize_0_1_2),
        );
        this
    }
}

impl tuple_TNode_JSAny_ref_TNode_Map_ref {
    #[inline]
    pub unsafe fn op_assign_TNode_JSAny_TNode_Map_0(
        this: *mut Self,
        __tuple: *mut tuple_TNode_JSAny_TNode_Map,
    ) -> *mut Self {
        __memberwise_forward_assign_4eb7(
            this,
            __tuple,
            rt::zeroed!(__type_list_TNode_JSAny_TNode_Map),
            rt::zeroed!(__integer_sequence_usize_0_1),
        );
        this
    }
}

impl tuple_d86c {
    #[inline]
    pub unsafe fn op_assign_TNode_JSArray_94b3(this: *mut Self, __pair: *mut pair_TNode_JSArray_1f9d) -> *mut Self {
        *get_0_8857(this) = (*__pair).first;
        *get_1_7451(this) = (*__pair).second;
        this
    }
}

impl tuple_TNode_Object_ref_d666 {
    #[inline]
    pub unsafe fn op_assign_TNode_Object_TNode_Boolean_0(
        this: *mut Self,
        __pair: *mut pair_TNode_Object_TNode_Boolean,
    ) -> *mut Self {
        *get_0_439b(this) = (*__pair).first;
        *get_1_3c53(this) = (*__pair).second;
        this
    }
}

impl tuple_TNode_Object_ref_0e94 {
    #[inline]
    pub unsafe fn op_assign_TNode_Object_TNode_Object_0(
        this: *mut Self,
        __pair: *mut pair_TNode_Object_TNode_Object,
    ) -> *mut Self {
        *get_0_f37a(this) = (*__pair).first;
        *get_1_9b5c(this) = (*__pair).second;
        this
    }
}

impl tuple_6058 {
    #[inline]
    pub unsafe fn op_assign_36a8(this: *mut Self, __pair: *mut pair_2c20) -> *mut Self {
        *get_0_47c6(this) = (*__pair).first;
        *get_1_cfde(this) = (*__pair).second;
        this
    }
}

impl tuple_a65e {
    #[inline]
    pub unsafe fn op_assign_77bd(this: *mut Self, __pair: *mut pair_a0c8) -> *mut Self {
        *get_0_48c9(this) = (*__pair).first;
        *get_1_ca07(this) = (*__pair).second;
        this
    }
}

impl tuple_19fe {
    #[inline]
    pub unsafe fn op_assign_TNode_RawPtrT_TNode_BoolT_0(
        this: *mut Self,
        __pair: *mut pair_TNode_RawPtrT_TNode_BoolT,
    ) -> *mut Self {
        *get_0_1ad8(this) = (*__pair).first;
        *get_1_5ee5(this) = (*__pair).second;
        this
    }
}

impl tuple_9a6d {
    #[inline]
    pub unsafe fn op_assign_TNode_JSArray_f0d8(this: *mut Self, __pair: *mut pair_TNode_JSArray_1f9d) -> *mut Self {
        TypedCodeAssemblerVariable_JSArray::op_assign(get_0_d795(this), (*__pair).first);
        TypedCodeAssemblerVariable_FixedArrayBase::op_assign(get_1_3828(this), (*__pair).second);
        this
    }
}

#[inline]
pub unsafe fn get_0_8857(__t: *mut tuple_d86c) -> *mut TNode_JSArray {
    __tuple_leaf_0_TNode_JSArray_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSArray_ref_0)
}

#[inline]
pub unsafe fn get_0_439b(__t: *mut tuple_TNode_Object_ref_d666) -> *mut TNode_Object {
    __tuple_leaf_0_TNode_Object_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_1530(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode_Object {
    __tuple_leaf_0_TNode_Object_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_f37a(__t: *mut tuple_TNode_Object_ref_0e94) -> *mut TNode_Object {
    __tuple_leaf_0_TNode_Object_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_47c6(__t: *mut tuple_6058) -> *mut TNode_OrderedHashMap {
    __tuple_leaf_0_TNode_OrderedHashMap_ref_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_TNode_OrderedHashMap_ref_0,
    )
}

#[inline]
pub unsafe fn get_0_48c9(__t: *mut tuple_a65e) -> *mut TNode_OrderedHashSet {
    __tuple_leaf_0_TNode_OrderedHashSet_ref_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_0_TNode_OrderedHashSet_ref_0,
    )
}

#[inline]
pub unsafe fn get_0_1ad8(__t: *mut tuple_19fe) -> *mut TNode_RawPtrT {
    __tuple_leaf_0_TNode_RawPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_RawPtrT_ref_0)
}

#[inline]
pub unsafe fn get_0_68b3(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode_JSAny {
    __tuple_leaf_0_TNode_JSAny_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_ref_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_ref_TNode_Map_ref(__t: *mut tuple_TNode_JSAny_ref_TNode_Map_ref) -> *mut TNode_JSAny {
    __tuple_leaf_0_TNode_JSAny_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_ref_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_4751(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode_JSAny {
    __tuple_leaf_0_TNode_JSAny_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_TNode_Map(__t: *mut tuple_TNode_JSAny_TNode_Map) -> *mut TNode_JSAny {
    __tuple_leaf_0_TNode_JSAny_0::get(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_0)
}

#[inline]
pub unsafe fn get_0_d795(__t: *mut tuple_9a6d) -> *mut TypedCodeAssemblerVariable_JSArray {
    __tuple_leaf_0_e498::get(&raw mut (*__t).__base_.base___tuple_leaf_0_e498)
}

#[inline]
pub unsafe fn get_1_7451(__t: *mut tuple_d86c) -> *mut TNode_FixedArrayBase {
    __tuple_leaf_1_TNode_FixedArrayBase_ref_0::get(
        &raw mut (*__t).__base_.base___tuple_leaf_1_TNode_FixedArrayBase_ref_0,
    )
}

#[inline]
pub unsafe fn get_1_3c53(__t: *mut tuple_TNode_Object_ref_d666) -> *mut TNode_Boolean {
    __tuple_leaf_1_TNode_Boolean_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Boolean_ref_0)
}

#[inline]
pub unsafe fn get_1_c7ad(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode_IntPtrT {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_9b5c(__t: *mut tuple_TNode_Object_ref_0e94) -> *mut TNode_Object {
    __tuple_leaf_1_TNode_Object_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_1_cfde(__t: *mut tuple_6058) -> *mut TNode_IntPtrT {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_ca07(__t: *mut tuple_a65e) -> *mut TNode_IntPtrT {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_5ee5(__t: *mut tuple_19fe) -> *mut TNode_BoolT {
    __tuple_leaf_1_TNode_BoolT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_BoolT_ref_0)
}

#[inline]
pub unsafe fn get_1_fef8(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode_IntPtrT {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_ref_TNode_Map_ref(__t: *mut tuple_TNode_JSAny_ref_TNode_Map_ref) -> *mut TNode_Map {
    __tuple_leaf_1_TNode_Map_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Map_ref_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_a9ad(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode_IntPtrT {
    __tuple_leaf_1_TNode_IntPtrT_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_TNode_Map(__t: *mut tuple_TNode_JSAny_TNode_Map) -> *mut TNode_Map {
    __tuple_leaf_1_TNode_Map_0::get(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Map_0)
}

#[inline]
pub unsafe fn get_1_3828(__t: *mut tuple_9a6d) -> *mut TypedCodeAssemblerVariable_FixedArrayBase {
    __tuple_leaf_1_967a::get(&raw mut (*__t).__base_.base___tuple_leaf_1_967a)
}

#[inline]
pub unsafe fn get_2_44d6(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode_IntPtrT {
    __tuple_leaf_2_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_2_55b4(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode_IntPtrT {
    __tuple_leaf_2_TNode_IntPtrT_ref_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_2_TNode_JSAny_0c2d(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode_IntPtrT {
    __tuple_leaf_2_TNode_IntPtrT_0::get(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_0)
}

#[inline]
pub unsafe fn tie_TNode_JSArray_bea5(__t: *mut TNode_JSArray, __t_2: *mut TNode_FixedArrayBase) -> tuple_d86c {
    tuple_d86c::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_Object_TNode_Boolean(
    __t: *mut TNode_Object,
    __t_2: *mut TNode_Boolean,
) -> tuple_TNode_Object_ref_d666 {
    tuple_TNode_Object_ref_d666::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_Object_b16a(
    __t: *mut TNode_Object,
    __t_2: *mut TNode_IntPtrT,
    __t_3: *mut TNode_IntPtrT,
) -> tuple_TNode_Object_ref_472e {
    tuple_TNode_Object_ref_472e::new__And_0(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_TNode_Object_TNode_Object(
    __t: *mut TNode_Object,
    __t_2: *mut TNode_Object,
) -> tuple_TNode_Object_ref_0e94 {
    tuple_TNode_Object_ref_0e94::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_0742(__t: *mut TNode_OrderedHashMap, __t_2: *mut TNode_IntPtrT) -> tuple_6058 {
    tuple_6058::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_48a3(__t: *mut TNode_OrderedHashSet, __t_2: *mut TNode_IntPtrT) -> tuple_a65e {
    tuple_a65e::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_RawPtrT_TNode_BoolT(__t: *mut TNode_RawPtrT, __t_2: *mut TNode_BoolT) -> tuple_19fe {
    tuple_19fe::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_JSAny_45f4(
    __t: *mut TNode_JSAny,
    __t_2: *mut TNode_IntPtrT,
    __t_3: *mut TNode_IntPtrT,
) -> tuple_TNode_JSAny_ref_9775 {
    tuple_TNode_JSAny_ref_9775::new__And_0(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_TNode_JSAny_TNode_Map(
    __t: *mut TNode_JSAny,
    __t_2: *mut TNode_Map,
) -> tuple_TNode_JSAny_ref_TNode_Map_ref {
    tuple_TNode_JSAny_ref_TNode_Map_ref::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn tie_d015(
    __t: *mut TypedCodeAssemblerVariable_JSArray,
    __t_2: *mut TypedCodeAssemblerVariable_FixedArrayBase,
) -> tuple_9a6d {
    tuple_9a6d::new__And_0(__t, __t_2)
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_ref(
    __f: *mut ResolveAll_431d_Lambda,
    __t: tuple,
    p3: integer_sequence_usize,
) -> tuple {
    __invoke_Lambda(__f)
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_4354(
    __f: *mut ResolveAll_be5b_Lambda,
    __t: *const tuple_ConstOrV_Float64_f64,
    p3: integer_sequence_usize_0,
) -> tuple_V_Float64 {
    __invoke_Lambda_ConstOrV_Float64_f64_ref(__f, get_0_ConstOrV_Float64_f64(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_76a1(
    __f: *mut ResolveAll_cd98_Lambda,
    __t: *const tuple_ConstOrV_Word32_u32,
    p3: integer_sequence_usize_0,
) -> tuple_V_Word32 {
    __invoke_Lambda_ConstOrV_Word32_u32_ref(__f, get_0_ConstOrV_Word32_u32(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_V_BigInt_ref_0(
    __f: *mut ResolveAll_31b9_Lambda,
    __t: *const tuple_V_BigInt,
    p3: integer_sequence_usize_0,
) -> tuple_V_BigInt {
    __invoke_Lambda_V_BigInt_ref(__f, *get_0_V_BigInt(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_V_Boolean_ref_0(
    __f: *mut ResolveAll_506a_Lambda,
    __t: *const tuple_V_Boolean,
    p3: integer_sequence_usize_0,
) -> tuple_V_Boolean {
    __invoke_Lambda_V_Boolean_ref(__f, *get_0_V_Boolean(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_V_Object_ref_0(
    __f: *mut ResolveAll_b3c6_Lambda,
    __t: *const tuple_V_Object,
    p3: integer_sequence_usize_0,
) -> tuple_V_Object {
    __invoke_Lambda_V_Object_ref(__f, *get_0_V_Object(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_V_String__ref_0(
    __f: *mut ResolveAll_c8e1_Lambda,
    __t: *const tuple_V_String_,
    p3: integer_sequence_usize_0,
) -> tuple_V_String_ {
    __invoke_Lambda_V_String__ref(__f, *get_0_V_String_(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_d0e0(
    __f: *mut ResolveAll_e7d1_Lambda,
    __t: *const tuple_V_Union_HeapNumber_Undefined,
    p3: integer_sequence_usize_0,
) -> tuple_V_Union_HeapNumber_Undefined {
    __invoke_Lambda_0846(__f, *get_0_V_Union_HeapNumber_Undefined(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_tuple_V_Number_ref_0(
    __f: *mut ResolveAll_2120_Lambda,
    __t: *const tuple_V_Number,
    p3: integer_sequence_usize_0,
) -> tuple_V_Number {
    __invoke_Lambda_V_Number_ref(__f, *get_0_V_Number(__t))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_ref(__f: *mut ResolveAll_431d_Lambda, __t: tuple) -> tuple {
    __apply_tuple_impl_Lambda_tuple_ref(__f, __t, rt::zeroed!(integer_sequence_usize))
}

#[inline]
pub unsafe fn apply_Lambda_42c1(
    __f: *mut ResolveAll_be5b_Lambda,
    __t: *const tuple_ConstOrV_Float64_f64,
) -> tuple_V_Float64 {
    __apply_tuple_impl_Lambda_4354(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_e992(
    __f: *mut ResolveAll_cd98_Lambda,
    __t: *const tuple_ConstOrV_Word32_u32,
) -> tuple_V_Word32 {
    __apply_tuple_impl_Lambda_76a1(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_V_BigInt_ref(
    __f: *mut ResolveAll_31b9_Lambda,
    __t: *const tuple_V_BigInt,
) -> tuple_V_BigInt {
    __apply_tuple_impl_Lambda_tuple_V_BigInt_ref_0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_V_Boolean_ref(
    __f: *mut ResolveAll_506a_Lambda,
    __t: *const tuple_V_Boolean,
) -> tuple_V_Boolean {
    __apply_tuple_impl_Lambda_tuple_V_Boolean_ref_0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_V_Object_ref(
    __f: *mut ResolveAll_b3c6_Lambda,
    __t: *const tuple_V_Object,
) -> tuple_V_Object {
    __apply_tuple_impl_Lambda_tuple_V_Object_ref_0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_V_String__ref(
    __f: *mut ResolveAll_c8e1_Lambda,
    __t: *const tuple_V_String_,
) -> tuple_V_String_ {
    __apply_tuple_impl_Lambda_tuple_V_String__ref_0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_1291(
    __f: *mut ResolveAll_e7d1_Lambda,
    __t: *const tuple_V_Union_HeapNumber_Undefined,
) -> tuple_V_Union_HeapNumber_Undefined {
    __apply_tuple_impl_Lambda_d0e0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_tuple_V_Number_ref(
    __f: *mut ResolveAll_2120_Lambda,
    __t: *const tuple_V_Number,
) -> tuple_V_Number {
    __apply_tuple_impl_Lambda_tuple_V_Number_ref_0(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

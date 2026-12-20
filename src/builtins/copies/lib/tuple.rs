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

use crate::lib::__type_traits::type_list::{__type_list_TNode_JSAny_TNode_Map, __type_list_TNode_JSAny_d5a9};
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize_0_1, integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    pair_2c20, pair_TNode_JSArray_1f9d, pair_TNode_Object_TNode_Boolean, pair_TNode_Object_TNode_Object,
    pair_TNode_RawPtrT_TNode_BoolT, pair_a0c8,
};
use crate::lib::tuple::{
    __Cr___tuple_leaf_ee905, __Cr_get_T_1094_2d401, __Cr_tuple_39ed7, __forward_args, __swallow,
    __tuple_leaf_0_TNode_JSAny_0, __tuple_leaf_0_TNode_JSAny_ref_0, __tuple_leaf_0_TNode_JSArray_ref_0,
    __tuple_leaf_0_TNode_Object_ref_0, __tuple_leaf_0_TNode_OrderedHashMap_ref_0,
    __tuple_leaf_0_TNode_OrderedHashSet_ref_0, __tuple_leaf_0_TNode_RawPtrT_ref_0, __tuple_leaf_0_e498,
    __tuple_leaf_1_967a, __tuple_leaf_1_TNode_BoolT_ref_0, __tuple_leaf_1_TNode_Boolean_ref_0,
    __tuple_leaf_1_TNode_FixedArrayBase_ref_0, __tuple_leaf_1_TNode_IntPtrT_0, __tuple_leaf_1_TNode_IntPtrT_ref_0,
    __tuple_leaf_1_TNode_Map_0, __tuple_leaf_1_TNode_Map_ref_0, __tuple_leaf_1_TNode_Object_ref_0,
    __tuple_leaf_2_TNode_IntPtrT_0, __tuple_leaf_2_TNode_IntPtrT_ref_0, tuple_19fe, tuple_6058, tuple_9a6d,
    tuple_InstanceType_Label_ptr_Distance, tuple_TNode_JSAny_92e7, tuple_TNode_JSAny_TNode_Map,
    tuple_TNode_JSAny_ref_9775, tuple_TNode_JSAny_ref_TNode_Map_ref, tuple_TNode_Object_ref_0e94,
    tuple_TNode_Object_ref_472e, tuple_TNode_Object_ref_d666, tuple_V_Float64, tuple_V_Word32, tuple_a65e, tuple_d86c,
};
use crate::src::builtins::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ConstOrV_Float64_f64_ref, __invoke_Lambda_ConstOrV_Word32_u32_ref,
};
use crate::src::codegen::label::{Label, Label_Distance};
use crate::src::codegen::tnode::{BoolT, IntPtrT, RawPtrT, TNode};
use crate::src::compiler::code_assembler::TypedCodeAssemblerVariable;
use crate::src::compiler::turboshaft::assembler::{ResolveAll_be5b_Lambda, ResolveAll_cd98_Lambda};
use crate::src::compiler::turboshaft::index::{ConstOrV_Float64_f64, ConstOrV_Word32_u32};
use crate::src::copies::lib::__utility::integer_sequence::__integer_sequence_usize_0_1_2;
use crate::src::copies::lib::tuple::{__swallow_i32_i32_i32, __tuple_impl_664a};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::map::Map;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Boolean;
use crate::src::objects::ordered_hash_table::{OrderedHashMap, OrderedHashSet};
use crate::src::objects::union::JSAny;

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
            base___tuple_leaf_0_InstanceType_0: __Cr___tuple_leaf_ee905::<0, u16>::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_Label_ptr_0: __Cr___tuple_leaf_ee905::<1, *mut Label>::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_Distance_0: __Cr___tuple_leaf_ee905::<2, u32>::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl __tuple_impl_969e {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_e9e5(
        p1: __forward_args,
        __args: *mut TNode<Object>,
        __args_3: *mut TNode<IntPtrT>,
        __args_4: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl __tuple_impl_6196 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_aabc(
        p1: __forward_args,
        __args: *mut TNode<JSAny>,
        __args_3: *mut TNode<IntPtrT>,
        __args_4: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_TNode_IntPtrT_ref_0: __tuple_leaf_2_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl __tuple_impl_f826 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_1a35(
        p1: __forward_args,
        __args: TNode<JSAny>,
        __args_3: TNode<IntPtrT>,
        __args_4: TNode<IntPtrT>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_IntPtrT_0: __tuple_leaf_1_TNode_IntPtrT_0::__Cr_new_T_373_ff57d(__args_3),
            base___tuple_leaf_2_TNode_IntPtrT_0: __tuple_leaf_2_TNode_IntPtrT_0::__Cr_new_T_373_ff57d(__args_4),
        }
    }
}

impl __tuple_impl_934a {
    #[inline]
    pub unsafe fn new_783f(
        p1: __forward_args,
        __args: *mut TNode<JSArray>,
        __args_3: *mut TNode<FixedArrayBase>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSArray_ref_0: __tuple_leaf_0_TNode_JSArray_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_FixedArrayBase_ref_0:
                __tuple_leaf_1_TNode_FixedArrayBase_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_094d {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_e7d8(
        p1: __forward_args,
        __args: *mut TNode<Object>,
        __args_3: *mut TNode<Boolean>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_Boolean_ref_0: __tuple_leaf_1_TNode_Boolean_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_dda1 {
    #[inline]
    pub unsafe fn new_TNode_Object_ref_1d83(
        p1: __forward_args,
        __args: *mut TNode<Object>,
        __args_3: *mut TNode<Object>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_Object_ref_0: __tuple_leaf_0_TNode_Object_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_Object_ref_0: __tuple_leaf_1_TNode_Object_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_6704 {
    #[inline]
    pub unsafe fn new_df4a(
        p1: __forward_args,
        __args: *mut TNode<OrderedHashMap>,
        __args_3: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_OrderedHashMap_ref_0:
                __tuple_leaf_0_TNode_OrderedHashMap_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_6e8f {
    #[inline]
    pub unsafe fn new_7fe5(
        p1: __forward_args,
        __args: *mut TNode<OrderedHashSet>,
        __args_3: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_OrderedHashSet_ref_0:
                __tuple_leaf_0_TNode_OrderedHashSet_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_IntPtrT_ref_0: __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_a653 {
    #[inline]
    pub unsafe fn new_9210(p1: __forward_args, __args: *mut TNode<RawPtrT>, __args_3: *mut TNode<BoolT>) -> Self {
        Self {
            base___tuple_leaf_0_TNode_RawPtrT_ref_0: __tuple_leaf_0_TNode_RawPtrT_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_BoolT_ref_0: __tuple_leaf_1_TNode_BoolT_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_8653 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_TNode_Map_ref(
        p1: __forward_args,
        __args: *mut TNode<JSAny>,
        __args_3: *mut TNode<Map>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_ref_0: __tuple_leaf_0_TNode_JSAny_ref_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_Map_ref_0: __tuple_leaf_1_TNode_Map_ref_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_887f {
    #[inline]
    pub unsafe fn new_TNode_JSAny_TNode_Map(p1: __forward_args, __args: TNode<JSAny>, __args_3: TNode<Map>) -> Self {
        Self {
            base___tuple_leaf_0_TNode_JSAny_0: __tuple_leaf_0_TNode_JSAny_0::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_TNode_Map_0: __tuple_leaf_1_TNode_Map_0::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

impl __tuple_impl_a4af {
    #[inline]
    pub unsafe fn new_3164(
        p1: __forward_args,
        __args: *mut TypedCodeAssemblerVariable<JSArray>,
        __args_3: *mut TypedCodeAssemblerVariable<FixedArrayBase>,
    ) -> Self {
        Self {
            base___tuple_leaf_0_e498: __tuple_leaf_0_e498::__Cr_new_T_373_ff57d(__args),
            base___tuple_leaf_1_967a: __tuple_leaf_1_967a::__Cr_new_T_373_ff57d(__args_3),
        }
    }
}

#[inline]
pub unsafe fn __memberwise_forward_assign_abf8(
    __dest: *mut tuple_TNode_Object_ref_472e,
    __source: *mut tuple_TNode_JSAny_92e7,
    p3: __type_list_TNode_JSAny_d5a9,
    p4: __integer_sequence_usize_0_1_2,
) {
    *get_0_1530(__dest) = TNode::<Object>::new_T::<JSAny>(*get_0_TNode_JSAny_4751(__source));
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
    __swallow(&mut 0, &mut {
        *get_1_TNode_JSAny_ref_TNode_Map_ref(__dest) = *get_1_TNode_JSAny_TNode_Map(__source);
        0
    });
}

impl tuple_d86c {
    /// tuple(const T&...) constructors (including allocator_arg_t variants)
    #[inline]
    pub unsafe fn new__And_0_TNode_JSArray_ref(__t: *mut TNode<JSArray>, __t_2: *mut TNode<FixedArrayBase>) -> Self {
        Self {
            __base_: __tuple_impl_934a::new_783f(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_TNode_JSArray_94b3(this: *mut Self, __pair: *mut pair_TNode_JSArray_1f9d) -> *mut Self {
        *get_0_8857(this) = (*__pair).first;
        *get_1_7451(this) = (*__pair).second;
        this
    }
}

impl tuple_TNode_Object_ref_d666 {
    #[inline]
    pub unsafe fn new__And_0_TNode_Object_ref_TNode_Boolean_ref_596(
        __t: *mut TNode<Object>,
        __t_2: *mut TNode<Boolean>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_094d::new_TNode_Object_ref_e7d8(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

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

impl tuple_TNode_Object_ref_472e {
    #[inline]
    pub unsafe fn new__And_0_TNode_Object_ref(
        __t: *mut TNode<Object>,
        __t_2: *mut TNode<IntPtrT>,
        __t_3: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_969e::new_TNode_Object_ref_e9e5(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }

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

impl tuple_TNode_Object_ref_0e94 {
    #[inline]
    pub unsafe fn new__And_0_TNode_Object_ref_TNode_Object_ref_596(
        __t: *mut TNode<Object>,
        __t_2: *mut TNode<Object>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_dda1::new_TNode_Object_ref_1d83(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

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
    pub unsafe fn new__And_0_TNode_OrderedHashMap_ref(
        __t: *mut TNode<OrderedHashMap>,
        __t_2: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_6704::new_df4a(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_36a8(this: *mut Self, __pair: *mut pair_2c20) -> *mut Self {
        *get_0_47c6(this) = (*__pair).first;
        *get_1_cfde(this) = (*__pair).second;
        this
    }
}

impl tuple_a65e {
    #[inline]
    pub unsafe fn new__And_0_TNode_OrderedHashSet_ref(
        __t: *mut TNode<OrderedHashSet>,
        __t_2: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_6e8f::new_7fe5(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_77bd(this: *mut Self, __pair: *mut pair_a0c8) -> *mut Self {
        *get_0_48c9(this) = (*__pair).first;
        *get_1_ca07(this) = (*__pair).second;
        this
    }
}

impl tuple_19fe {
    #[inline]
    pub unsafe fn new__And_0_TNode_RawPtrT_ref(__t: *mut TNode<RawPtrT>, __t_2: *mut TNode<BoolT>) -> Self {
        Self {
            __base_: __tuple_impl_a653::new_9210(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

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

impl tuple_TNode_JSAny_ref_9775 {
    #[inline]
    pub unsafe fn new__And_0_TNode_JSAny_ref(
        __t: *mut TNode<JSAny>,
        __t_2: *mut TNode<IntPtrT>,
        __t_3: *mut TNode<IntPtrT>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_6196::new_TNode_JSAny_ref_aabc(__forward_args { _empty: 0 }, __t, __t_2, __t_3),
            _of: std::marker::PhantomData,
        }
    }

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
    pub unsafe fn new__And_0_TNode_JSAny_ref(__t: *mut TNode<JSAny>, __t_2: *mut TNode<Map>) -> Self {
        Self {
            __base_: __tuple_impl_8653::new_TNode_JSAny_ref_TNode_Map_ref(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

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

impl tuple_9a6d {
    #[inline]
    pub unsafe fn new__And_0_TypedCodeAssemblerVariable_JSArray_ref(
        __t: *mut TypedCodeAssemblerVariable<JSArray>,
        __t_2: *mut TypedCodeAssemblerVariable<FixedArrayBase>,
    ) -> Self {
        Self {
            __base_: __tuple_impl_a4af::new_3164(__forward_args { _empty: 0 }, __t, __t_2),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn op_assign_TNode_JSArray_f0d8(this: *mut Self, __pair: *mut pair_TNode_JSArray_1f9d) -> *mut Self {
        TypedCodeAssemblerVariable::<JSArray>::op_assign(get_0_d795(this), (*__pair).first);
        TypedCodeAssemblerVariable::<FixedArrayBase>::op_assign(get_1_3828(this), (*__pair).second);
        this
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
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_TNode_JSAny_92e7 {
    #[inline]
    pub unsafe fn new_TNode_JSAny_ref_f92a(__u: TNode<JSAny>, __u_2: TNode<IntPtrT>, __u_3: TNode<IntPtrT>) -> Self {
        Self {
            __base_: __tuple_impl_f826::new_TNode_JSAny_ref_1a35(__forward_args { _empty: 0 }, __u, __u_2, __u_3),
            _of: std::marker::PhantomData,
        }
    }
}

impl tuple_TNode_JSAny_TNode_Map {
    #[inline]
    pub unsafe fn new_TNode_JSAny_TNode_Map_0(__u: TNode<JSAny>, __u_2: TNode<Map>) -> Self {
        Self {
            __base_: __tuple_impl_887f::new_TNode_JSAny_TNode_Map(__forward_args { _empty: 0 }, __u, __u_2),
            _of: std::marker::PhantomData,
        }
    }
}

// get

#[inline]
pub unsafe fn get_0_8857(__t: *mut tuple_d86c) -> *mut TNode<JSArray> {
    __tuple_leaf_0_TNode_JSArray_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSArray_ref_0)
}

#[inline]
pub unsafe fn get_0_439b(__t: *mut tuple_TNode_Object_ref_d666) -> *mut TNode<Object> {
    __tuple_leaf_0_TNode_Object_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_1530(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode<Object> {
    __tuple_leaf_0_TNode_Object_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_f37a(__t: *mut tuple_TNode_Object_ref_0e94) -> *mut TNode<Object> {
    __tuple_leaf_0_TNode_Object_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_0_47c6(__t: *mut tuple_6058) -> *mut TNode<OrderedHashMap> {
    __tuple_leaf_0_TNode_OrderedHashMap_ref_0::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_TNode_OrderedHashMap_ref_0,
    )
}

#[inline]
pub unsafe fn get_0_48c9(__t: *mut tuple_a65e) -> *mut TNode<OrderedHashSet> {
    __tuple_leaf_0_TNode_OrderedHashSet_ref_0::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_0_TNode_OrderedHashSet_ref_0,
    )
}

#[inline]
pub unsafe fn get_0_1ad8(__t: *mut tuple_19fe) -> *mut TNode<RawPtrT> {
    __tuple_leaf_0_TNode_RawPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_RawPtrT_ref_0)
}

#[inline]
pub unsafe fn get_0_68b3(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode<JSAny> {
    __tuple_leaf_0_TNode_JSAny_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_ref_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_ref_TNode_Map_ref(__t: *mut tuple_TNode_JSAny_ref_TNode_Map_ref) -> *mut TNode<JSAny> {
    __tuple_leaf_0_TNode_JSAny_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_ref_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_4751(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode<JSAny> {
    __tuple_leaf_0_TNode_JSAny_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_0)
}

#[inline]
pub unsafe fn get_0_TNode_JSAny_TNode_Map(__t: *mut tuple_TNode_JSAny_TNode_Map) -> *mut TNode<JSAny> {
    __tuple_leaf_0_TNode_JSAny_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_0_TNode_JSAny_0)
}

#[inline]
pub unsafe fn get_0_d795(__t: *mut tuple_9a6d) -> *mut TypedCodeAssemblerVariable<JSArray> {
    __tuple_leaf_0_e498::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_0_e498)
}

#[inline]
pub unsafe fn get_1_7451(__t: *mut tuple_d86c) -> *mut TNode<FixedArrayBase> {
    __tuple_leaf_1_TNode_FixedArrayBase_ref_0::__Cr_get_6bd9f(
        &raw mut (*__t).__base_.base___tuple_leaf_1_TNode_FixedArrayBase_ref_0,
    )
}

#[inline]
pub unsafe fn get_1_3c53(__t: *mut tuple_TNode_Object_ref_d666) -> *mut TNode<Boolean> {
    __tuple_leaf_1_TNode_Boolean_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Boolean_ref_0)
}

#[inline]
pub unsafe fn get_1_c7ad(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode<IntPtrT> {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_9b5c(__t: *mut tuple_TNode_Object_ref_0e94) -> *mut TNode<Object> {
    __tuple_leaf_1_TNode_Object_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Object_ref_0)
}

#[inline]
pub unsafe fn get_1_cfde(__t: *mut tuple_6058) -> *mut TNode<IntPtrT> {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_ca07(__t: *mut tuple_a65e) -> *mut TNode<IntPtrT> {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_5ee5(__t: *mut tuple_19fe) -> *mut TNode<BoolT> {
    __tuple_leaf_1_TNode_BoolT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_BoolT_ref_0)
}

#[inline]
pub unsafe fn get_1_fef8(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode<IntPtrT> {
    __tuple_leaf_1_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_ref_TNode_Map_ref(__t: *mut tuple_TNode_JSAny_ref_TNode_Map_ref) -> *mut TNode<Map> {
    __tuple_leaf_1_TNode_Map_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Map_ref_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_a9ad(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode<IntPtrT> {
    __tuple_leaf_1_TNode_IntPtrT_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_IntPtrT_0)
}

#[inline]
pub unsafe fn get_1_TNode_JSAny_TNode_Map(__t: *mut tuple_TNode_JSAny_TNode_Map) -> *mut TNode<Map> {
    __tuple_leaf_1_TNode_Map_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_1_TNode_Map_0)
}

#[inline]
pub unsafe fn get_1_3828(__t: *mut tuple_9a6d) -> *mut TypedCodeAssemblerVariable<FixedArrayBase> {
    __tuple_leaf_1_967a::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_1_967a)
}

#[inline]
pub unsafe fn get_2_44d6(__t: *mut tuple_TNode_Object_ref_472e) -> *mut TNode<IntPtrT> {
    __tuple_leaf_2_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_2_55b4(__t: *mut tuple_TNode_JSAny_ref_9775) -> *mut TNode<IntPtrT> {
    __tuple_leaf_2_TNode_IntPtrT_ref_0::__Cr_get_6bd9f(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_ref_0)
}

#[inline]
pub unsafe fn get_2_TNode_JSAny_0c2d(__t: *mut tuple_TNode_JSAny_92e7) -> *mut TNode<IntPtrT> {
    __tuple_leaf_2_TNode_IntPtrT_0::__Cr_get_de6a9(&raw mut (*__t).__base_.base___tuple_leaf_2_TNode_IntPtrT_0)
}

// tie

#[inline]
pub unsafe fn tie_TNode_JSArray_bea5(__t: *mut TNode<JSArray>, __t_2: *mut TNode<FixedArrayBase>) -> tuple_d86c {
    tuple_d86c::new__And_0_TNode_JSArray_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_Object_TNode_Boolean(
    __t: *mut TNode<Object>,
    __t_2: *mut TNode<Boolean>,
) -> tuple_TNode_Object_ref_d666 {
    tuple_TNode_Object_ref_d666::new__And_0_TNode_Object_ref_TNode_Boolean_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_Object_b16a(
    __t: *mut TNode<Object>,
    __t_2: *mut TNode<IntPtrT>,
    __t_3: *mut TNode<IntPtrT>,
) -> tuple_TNode_Object_ref_472e {
    tuple_TNode_Object_ref_472e::new__And_0_TNode_Object_ref(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_TNode_Object_TNode_Object(
    __t: *mut TNode<Object>,
    __t_2: *mut TNode<Object>,
) -> tuple_TNode_Object_ref_0e94 {
    tuple_TNode_Object_ref_0e94::new__And_0_TNode_Object_ref_TNode_Object_ref_596(__t, __t_2)
}

#[inline]
pub unsafe fn tie_0742(__t: *mut TNode<OrderedHashMap>, __t_2: *mut TNode<IntPtrT>) -> tuple_6058 {
    tuple_6058::new__And_0_TNode_OrderedHashMap_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_48a3(__t: *mut TNode<OrderedHashSet>, __t_2: *mut TNode<IntPtrT>) -> tuple_a65e {
    tuple_a65e::new__And_0_TNode_OrderedHashSet_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_RawPtrT_TNode_BoolT(__t: *mut TNode<RawPtrT>, __t_2: *mut TNode<BoolT>) -> tuple_19fe {
    tuple_19fe::new__And_0_TNode_RawPtrT_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_TNode_JSAny_45f4(
    __t: *mut TNode<JSAny>,
    __t_2: *mut TNode<IntPtrT>,
    __t_3: *mut TNode<IntPtrT>,
) -> tuple_TNode_JSAny_ref_9775 {
    tuple_TNode_JSAny_ref_9775::new__And_0_TNode_JSAny_ref(__t, __t_2, __t_3)
}

#[inline]
pub unsafe fn tie_TNode_JSAny_TNode_Map(
    __t: *mut TNode<JSAny>,
    __t_2: *mut TNode<Map>,
) -> tuple_TNode_JSAny_ref_TNode_Map_ref {
    tuple_TNode_JSAny_ref_TNode_Map_ref::new__And_0_TNode_JSAny_ref(__t, __t_2)
}

#[inline]
pub unsafe fn tie_d015(
    __t: *mut TypedCodeAssemblerVariable<JSArray>,
    __t_2: *mut TypedCodeAssemblerVariable<FixedArrayBase>,
) -> tuple_9a6d {
    tuple_9a6d::new__And_0_TypedCodeAssemblerVariable_JSArray_ref(__t, __t_2)
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_4354(
    __f: *mut ResolveAll_be5b_Lambda,
    __t: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
    p3: integer_sequence_usize_0,
) -> tuple_V_Float64 {
    __invoke_Lambda_ConstOrV_Float64_f64_ref(__f, __Cr_get_T_1094_2d401::<ConstOrV_Float64_f64>(__t))
}

#[inline]
pub unsafe fn __apply_tuple_impl_Lambda_76a1(
    __f: *mut ResolveAll_cd98_Lambda,
    __t: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
    p3: integer_sequence_usize_0,
) -> tuple_V_Word32 {
    __invoke_Lambda_ConstOrV_Word32_u32_ref(__f, __Cr_get_T_1094_2d401::<ConstOrV_Word32_u32>(__t))
}

#[inline]
pub unsafe fn apply_Lambda_42c1(
    __f: *mut ResolveAll_be5b_Lambda,
    __t: *const __Cr_tuple_39ed7<ConstOrV_Float64_f64>,
) -> tuple_V_Float64 {
    __apply_tuple_impl_Lambda_4354(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

#[inline]
pub unsafe fn apply_Lambda_e992(
    __f: *mut ResolveAll_cd98_Lambda,
    __t: *const __Cr_tuple_39ed7<ConstOrV_Word32_u32>,
) -> tuple_V_Word32 {
    __apply_tuple_impl_Lambda_76a1(__f, __t, rt::zeroed!(integer_sequence_usize_0))
}

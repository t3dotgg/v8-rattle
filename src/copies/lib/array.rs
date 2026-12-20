// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/array

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::include::cppgc::internal::persistent_node::PersistentNode;
use crate::include::v8_internal::ExternalPointerTag;
use crate::lib::__algorithm::equal::__Cr_equal_T_T_T_258_7fa05;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::empty::__empty;
use crate::lib::__utility::integer_sequence::{
    __Cr_integer_sequence_092f5, __Cr_integer_sequence_6d1a1, __Cr_integer_sequence_70f9b, __Cr_integer_sequence_9525d,
    __Cr_integer_sequence_b668b,
};
use crate::lib::__utility::pair::pair;
use crate::lib::array::{
    __Cr_array_92459, __Cr_array_b7f31, array_DirectHandle_Object_2, array_pair_MutablePage_ptr_usize_128,
    array_string_view_2, array_string_view_3, array_string_view_4, array_string_view_5, array_string_view_6,
    array_string_view_9,
};
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::backend::instruction_selector::FlagsContinuation_ConditionalCompare;
use crate::src::compiler::backend::register_allocator::LifetimePosition;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__utility::integer_sequence::integer_sequence_usize_0_1_2_3_4_5;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::cppgc_internal::free_list::FreeList_Entry;
use crate::src::heap::mutable_page::MutablePage;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;

impl __Cr_array_b7f31<PersistentNode, 256> {
    #[inline]
    pub unsafe fn __Cr_ctor_2ce0b(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).__elems_ as *mut PersistentNode,
            rt::len(&raw const (*this).__elems_),
            |e_1| *e_1 = PersistentNode::new(),
        );
    }
}

impl array_pair_MutablePage_ptr_usize_128 {
    #[inline]
    pub unsafe fn __Cr_ctor_18989(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).__elems_ as *mut pair<*mut MutablePage, usize>,
            rt::len(&raw const (*this).__elems_),
            |e_1| *e_1 = pair::<*mut MutablePage, usize>::__Cr_new_134_ef227(),
        );
    }
}

impl array_DirectHandle_Object_2 {
    #[inline]
    pub unsafe fn __Cr_new_8ec92() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([DirectHandle<Object>; 2]);
                rt::construct_array(&raw mut v_1 as *mut DirectHandle<Object>, rt::len(&raw const v_1), |e_2| {
                    *e_2 = DirectHandle::<Object>::new()
                });
                v_1
            },
        }
    }
}

impl __Cr_array_b7f31<Tagged_Object, 2> {
    #[inline]
    pub unsafe fn __Cr_new_5b47d() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([Tagged_Object; 2]);
                rt::construct_array(&raw mut v_1 as *mut Tagged_Object, rt::len(&raw const v_1), |e_2| {
                    *e_2 = Tagged_Object::new()
                });
                v_1
            },
        }
    }
}

impl __Cr_array_b7f31<FlagsContinuation_ConditionalCompare, 4> {
    #[inline]
    pub unsafe fn __Cr_new_67e7c() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([FlagsContinuation_ConditionalCompare; 4]);
                rt::construct_array(
                    &raw mut v_1 as *mut FlagsContinuation_ConditionalCompare,
                    rt::len(&raw const v_1),
                    |e_2| *e_2 = FlagsContinuation_ConditionalCompare::new(),
                );
                v_1
            },
        }
    }
}

impl __Cr_array_b7f31<LifetimePosition, 32> {
    #[inline]
    pub unsafe fn __Cr_new_1e751() -> Self {
        Self {
            __elems_: {
                rt::local!(v_1, [LifetimePosition; 32]);
                rt::construct_array(v_1 as *mut LifetimePosition, rt::len(v_1), |e_2| *e_2 = LifetimePosition::new());
                *v_1
            },
        }
    }
}

impl __Cr_array_b7f31<OpIndex, 2> {
    #[inline]
    pub unsafe fn __Cr_new_56d88() -> Self {
        Self {
            __elems_: {
                let mut v_1 = rt::room!([OpIndex; 2]);
                rt::construct_array(&raw mut v_1 as *mut OpIndex, rt::len(&raw const v_1), |e_2| *e_2 = OpIndex::new());
                v_1
            },
        }
    }
}

impl __Cr_array_b7f31<*mut FreeList_Entry, 17> {
    #[inline]
    pub unsafe fn cbegin(this: *const Self) -> __wrap_iter<*const *mut FreeList_Entry> { Self::begin_const(this) }

    #[inline]
    pub unsafe fn cend(this: *const Self) -> __wrap_iter<*const *mut FreeList_Entry> { Self::end_const(this) }
}

#[repr(C, align(2))]
#[derive(Clone, Copy)]
pub struct array_ExternalPointerTag_0 {
    pub __elems_: [__empty; 2],
}

impl array_ExternalPointerTag_0 {
    #[inline]
    pub unsafe fn data(self) -> *const ExternalPointerTag { std::ptr::null::<ExternalPointerTag>() }

    #[inline]
    pub unsafe fn begin(self) -> __wrap_iter<*const u16> { __wrap_iter::<*const u16>::new_T(self.data()) }

    #[inline]
    pub unsafe fn end(self) -> __wrap_iter<*const u16> { __wrap_iter::<*const u16>::new_T(self.data()) }
}

impl __Cr_array_92459<*mut ValueNode> {
    /// iterators:
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> {
        __wrap_iter::<*mut *mut ValueNode>::new_T(Self::data(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut *mut ValueNode> {
        __wrap_iter::<*mut *mut ValueNode>::new_T(Self::data(this))
    }
}

impl __Cr_array_92459<*mut Node> {
    /// element access:
    #[inline]
    pub unsafe fn op_index(this: *mut Self, p1: usize) -> *mut *mut Node {
        __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"array:428: libc++ Hardening assertion false failed: cannot call array<T, 0>::operator[] on a zero-sized array\n".as_ptr())
    }
}

#[inline]
pub unsafe fn op_eq_ValueNode_ptr_6(
    __x: *const __Cr_array_b7f31<*mut ValueNode, 6>,
    __y: *const __Cr_array_b7f31<*mut ValueNode, 6>,
) -> bool {
    __Cr_equal_T_T_T_258_7fa05::<*mut ValueNode>(
        __Cr_array_b7f31::<*mut ValueNode, 6>::begin_const(__x),
        __Cr_array_b7f31::<*mut ValueNode, 6>::end_const(__x),
        __Cr_array_b7f31::<*mut ValueNode, 6>::begin_const(__y),
    )
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_2_0_1(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 2],
    p2: __Cr_integer_sequence_9525d<usize>,
) -> array_string_view_2 {
    array_string_view_2 { __elems_: [(*__arr)[0], (*__arr)[1]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_3_0_1_2(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 3],
    p2: __Cr_integer_sequence_b668b<usize>,
) -> array_string_view_3 {
    array_string_view_3 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_4_0_1_2_3(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 4],
    p2: __Cr_integer_sequence_6d1a1<usize>,
) -> array_string_view_4 {
    array_string_view_4 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_5_0_1_2_3_4(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 5],
    p2: __Cr_integer_sequence_092f5<usize>,
) -> array_string_view_5 {
    array_string_view_5 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_const_string_view_6_0_1_2_3_4_5(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 6],
    p2: integer_sequence_usize_0_1_2_3_4_5,
) -> array_string_view_6 {
    array_string_view_6 { __elems_: [(*__arr)[0], (*__arr)[1], (*__arr)[2], (*__arr)[3], (*__arr)[4], (*__arr)[5]] }
}

#[inline]
pub unsafe fn __to_array_rvalue_impl_a2e0(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 9],
    p2: __Cr_integer_sequence_70f9b<usize>,
) -> array_string_view_9 {
    array_string_view_9 {
        __elems_: [
            (*__arr)[0],
            (*__arr)[1],
            (*__arr)[2],
            (*__arr)[3],
            (*__arr)[4],
            (*__arr)[5],
            (*__arr)[6],
            (*__arr)[7],
            (*__arr)[8],
        ],
    }
}

#[inline]
pub unsafe fn to_array_const_string_view_2(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 2],
) -> array_string_view_2 {
    __to_array_rvalue_impl_const_string_view_2_0_1(__arr, rt::zeroed!(__Cr_integer_sequence_9525d<usize>))
}

#[inline]
pub unsafe fn to_array_const_string_view_3(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 3],
) -> array_string_view_3 {
    __to_array_rvalue_impl_const_string_view_3_0_1_2(__arr, rt::zeroed!(__Cr_integer_sequence_b668b<usize>))
}

#[inline]
pub unsafe fn to_array_const_string_view_4(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 4],
) -> array_string_view_4 {
    __to_array_rvalue_impl_const_string_view_4_0_1_2_3(__arr, rt::zeroed!(__Cr_integer_sequence_6d1a1<usize>))
}

#[inline]
pub unsafe fn to_array_const_string_view_5(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 5],
) -> array_string_view_5 {
    __to_array_rvalue_impl_const_string_view_5_0_1_2_3_4(__arr, rt::zeroed!(__Cr_integer_sequence_092f5<usize>))
}

#[inline]
pub unsafe fn to_array_const_string_view_6(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 6],
) -> array_string_view_6 {
    __to_array_rvalue_impl_const_string_view_6_0_1_2_3_4_5(__arr, rt::zeroed!(integer_sequence_usize_0_1_2_3_4_5))
}

#[inline]
pub unsafe fn to_array_const_string_view_9(
    __arr: *const [basic_string_view<i8, char_traits_i8>; 9],
) -> array_string_view_9 {
    __to_array_rvalue_impl_a2e0(__arr, rt::zeroed!(__Cr_integer_sequence_70f9b<usize>))
}

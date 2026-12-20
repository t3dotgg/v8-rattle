//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/optional.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::__optional::optional::{
    __Cr___optional_copy_assign_base_754c9, __Cr___optional_copy_base_def05, __Cr___optional_destruct_base_48189,
    __Cr___optional_move_assign_base_0df29, __Cr_optional_15d95, __optional_move_base_TNode_AllocationSite_1,
    __optional_move_base_isize_1, __optional_storage_base_CodeStubArguments,
    __optional_storage_base_TNode_AllocationSite, __optional_storage_base_TNode_Object, __optional_storage_base_isize,
};
use crate::lib::__utility::in_place::{in_place, in_place_t};
use crate::src::builtins::copies::lib::__memory::construct_at::{__construct_at_8ee1, __construct_at_TNode_Object_e4d9};
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssembler_CheckedNode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;

impl __Cr___optional_destruct_base_48189<isize> {
    #[inline]
    pub unsafe fn __Cr_new_usize_in_place_t_usize_ref_132_d3799(p1: in_place_t, __args: usize) -> Self {
        Self { __val_: __args as isize, __engaged_: true }
    }
}

impl __Cr___optional_destruct_base_48189<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn new_CheckedNode_HeapObject_1(
        p1: in_place_t,
        __args: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self {
            __val_: <CodeAssembler_CheckedNode<HeapObject, true>>::to_TNode_AllocationSite(__args),
            __engaged_: true,
        }
    }
}

impl __optional_storage_base_isize {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_7905c(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<isize>::__Cr_new_usize_in_place_t_usize_ref_132_d3799(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_TNode_AllocationSite {
    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self {
            base: __Cr___optional_destruct_base_48189::<TNode<AllocationSite>>::new_CheckedNode_HeapObject_1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_storage_base_CodeStubArguments {
    #[inline]
    pub unsafe fn __construct_Function_ptr_ref_4294(
        this: *mut Self,
        __args: *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) {
        __construct_at_8ee1(&raw mut (*this).base.__val_, __args, __args_2);
        (*this).base.__engaged_ = true;
    }
}

impl __optional_storage_base_TNode_Object {
    #[inline]
    pub unsafe fn __construct_TNode_String_(this: *mut Self, __args: TNode<String_>) {
        __construct_at_TNode_Object_e4d9(&raw mut (*this).base.__val_, __args);
        (*this).base.__engaged_ = true;
    }
}

impl __Cr___optional_copy_base_def05<isize> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_eccd1(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_storage_base_isize::__Cr_new_in_place_t_usize_ref_7905c(p1, p2) }
    }
}

impl __Cr___optional_copy_base_def05<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: __optional_storage_base_TNode_AllocationSite::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }
}

impl __optional_move_base_isize_1 {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_e3333(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<isize>::__Cr_new_in_place_t_usize_ref_eccd1(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_move_base_TNode_AllocationSite_1 {
    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self {
            base: __Cr___optional_copy_base_def05::<TNode<AllocationSite>>::new_in_place_t_CheckedNode_HeapObject_1_ref(
                p1, p2,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr___optional_copy_assign_base_754c9<isize> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_f806b(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_move_base_isize_1::__Cr_new_in_place_t_usize_ref_e3333(p1, p2) }
    }
}

impl __Cr___optional_copy_assign_base_754c9<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: __optional_move_base_TNode_AllocationSite_1::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<isize> {
    #[inline]
    pub unsafe fn __Cr_new_in_place_t_usize_ref_f48d0(p1: in_place_t, p2: usize) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<isize>::__Cr_new_in_place_t_usize_ref_f806b(p1, p2) }
    }
}

impl __Cr___optional_move_assign_base_0df29<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn new_in_place_t_CheckedNode_HeapObject_1_ref(
        p1: in_place_t,
        p2: *mut CodeAssembler_CheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: __Cr___optional_copy_assign_base_754c9::<TNode<AllocationSite>>::new_in_place_t_CheckedNode_HeapObject_1_ref(p1, p2) }
    }
}

impl __Cr_optional_15d95<isize> {
    #[inline]
    pub unsafe fn __Cr_new_usize_0_usize_ref_389_192f4(__v: usize) -> Self {
        Self {
            base: __Cr___optional_move_assign_base_0df29::<isize>::__Cr_new_in_place_t_usize_ref_f48d0(in_place, __v),
        }
    }
}

impl __Cr_optional_15d95<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn new_CheckedNode_HeapObject_1_0(__v: *mut CodeAssembler_CheckedNode<HeapObject, true>) -> Self {
        Self { base: __Cr___optional_move_assign_base_0df29::<TNode<AllocationSite>>::new_in_place_t_CheckedNode_HeapObject_1_ref(in_place, __v) }
    }
}

impl __Cr_optional_15d95<TNode<Object>> {
    /// LWG2756
    #[inline]
    pub unsafe fn op_assign_TNode_String__0(this: *mut Self, __v: TNode<String_>) -> *mut Self {
        if (*this).base.base.base.base.base.__Cr_has_value_const_bef97() {
            *__optional_storage_base_TNode_Object::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base) =
                TNode::<Object>::new_T::<String_>(__v);
        } else {
            __optional_storage_base_TNode_Object::__construct_TNode_String_(
                &raw mut (*this).base.base.base.base.base,
                __v,
            );
        }
        this
    }
}

impl __Cr_optional_15d95<CodeStubArguments> {
    #[inline]
    pub unsafe fn emplace_Function_ptr_ref_20a9(
        this: *mut Self,
        __args: *mut *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) -> *mut CodeStubArguments {
        __Cr___optional_destruct_base_48189::<CodeStubArguments>::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base_CodeStubArguments::__construct_Function_ptr_ref_4294(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        __optional_storage_base_CodeStubArguments::__Cr___get_96e0b(&raw mut (*this).base.base.base.base.base)
    }
}

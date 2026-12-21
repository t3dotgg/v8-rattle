//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use std::marker::PhantomData;
use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalMoveBaseTrue, __optional_copy_assign_base, __optional_copy_base,
    __optional_move_assign_base, __optional_storage_base, nullopt_t, optional_2, optional_3,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::builtins::copies::lib::memory::__construct_at_code_stub_arguments;
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};

// [optional.nullops] Comparison with nullopt

#[inline]
pub unsafe fn eq(__x: optional_3<TNode<Smi>>, p2: nullopt_t) -> bool { !__x.to_bool() }

#[inline]
pub unsafe fn ne(__x: Ptr<optional_3<TNode<JSAny>>>, __v: Ptr<TNode<JSAny>>) -> bool {
    if __x.base.base.base.base.base.has_value() {
        return (*__x).deref().to_node_ptr() != __v.to_node_ptr();
    }
    true
}

impl OptionalDestructBaseTrue<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_usize(p1: in_place_t, __args: usize) -> Self {
        Self { __val: __args as isize, __engaged: true }
    }
}

impl __optional_storage_base<isize, OptionalDestructBaseTrue<isize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalDestructBaseTrue::<isize>::with_in_place_t_usize(p1, p2), _of: PhantomData }
    }
}

impl __optional_storage_base<CodeStubArguments, OptionalDestructBaseTrue<CodeStubArguments>> {
    #[inline]
    pub unsafe fn __construct_function(&self, __args: Ptr<Function>, __args_2: Ptr<TorqueStructArguments>) {
        __construct_at_code_stub_arguments(self.__val.p(), __args, __args_2);
        self.m().__engaged = true;
    }
}

impl __optional_copy_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self {
            base: __optional_storage_base::<isize, OptionalDestructBaseTrue<isize>>::with_in_place_t_and__usize(p1, p2),
        }
    }
}

impl OptionalMoveBaseTrue<isize, __optional_copy_base<isize>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base::<isize>::with_in_place_t_and__usize(p1, p2), _of: PhantomData }
    }
}

impl __optional_copy_assign_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseTrue::<isize, __optional_copy_base<isize>>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_move_assign_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base::<isize>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl optional_2<isize> {
    #[inline]
    pub unsafe fn from_value_usize(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<isize>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }
}

impl optional_3<CodeStubArguments> {
    #[inline]
    pub unsafe fn emplace_torque_struct_arguments(
        &self,
        __args: Ptr<Ptr<Function>>,
        __args_2: Ptr<TorqueStructArguments>,
    ) -> Ptr<CodeStubArguments> {
        self.base.reset();
        self.base.__construct_function(*__args, __args_2);
        self.base.__get_mut()
    }
}

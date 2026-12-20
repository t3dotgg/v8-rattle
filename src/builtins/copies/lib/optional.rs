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
    __optional_move_assign_base, __optional_storage_base, nullopt_t, optional,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::codegen::tnode::TNode;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::RootIndex;

#[inline]
pub unsafe fn ne(__x: *const optional<TNode<JSAny>>, __v: *const TNode<JSAny>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::deref(__x)).to_node_ptr() != (*__v).to_node_ptr();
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

impl optional<RootIndex> {
    #[inline]
    pub unsafe fn from_nullopt_t_root_index(p1: nullopt_t) -> Self {
        Self { base: __optional_move_assign_base::<RootIndex>::new_root_index() }
    }
}

impl optional<isize> {
    #[inline]
    pub unsafe fn from_value_usize(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<isize>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }
}

impl optional<CodeStubArguments> {
    #[inline]
    pub unsafe fn emplace_function(
        this: *mut Self,
        __args: *mut *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) -> *mut CodeStubArguments {
        OptionalDestructBaseTrue::reset(&raw mut (*this).base.base.base.base.base.base);
        __optional_storage_base::<CodeStubArguments, OptionalDestructBaseTrue<CodeStubArguments>>::__construct_with_2_args::<*mut *mut Function, *mut TorqueStructArguments, *mut Function, *mut TorqueStructArguments>(&raw mut (*this).base.base.base.base.base, *__args, __args_2);
        __optional_storage_base::<CodeStubArguments, OptionalDestructBaseTrue<CodeStubArguments>>::__get_mut(
            &raw mut (*this).base.base.base.base.base,
        )
    }
}

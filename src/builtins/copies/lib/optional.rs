//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__optional/comparison.h, third_party/libc++/src/include/__optional/optional.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::optional::{
    OptionalDestructBaseTrue, OptionalMoveBaseAllocationSite, OptionalMoveBaseIsize, OptionalStorageBaseAllocationSite,
    OptionalStorageBaseCodeStubArguments, OptionalStorageBaseIsize, __optional_copy_assign_base, __optional_copy_base,
    __optional_move_assign_base, nullopt_t, optional,
};
use crate::lib::utility::{IN_PLACE, in_place_t};
use crate::src::builtins::copies::lib::memory::__construct_at_code_stub_arguments;
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::CodeStubArguments;
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::CodeAssemblerCheckedNode;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::union::UnionHeapNumberBigInt;
use crate::src::roots::roots::RootIndex;

#[inline]
pub unsafe fn ne(__x: *const optional<TNode<UnionHeapNumberBigInt>>, __v: *const TNode<UnionHeapNumberBigInt>) -> bool {
    if (*__x).base.base.base.base.base.has_value() {
        return (*optional::<TNode<UnionHeapNumberBigInt>>::deref(__x)).to_node_ptr() != (*__v).to_node_ptr();
    }
    true
}

impl OptionalDestructBaseTrue<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_usize(p1: in_place_t, __args: usize) -> Self {
        Self { __val: __args as isize, __engaged: true }
    }
}

impl OptionalDestructBaseTrue<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn with_in_place_t_heap_object(
        p1: in_place_t,
        __args: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self { __val: <CodeAssemblerCheckedNode<HeapObject, true>>::to_allocation_site_t_node(__args), __engaged: true }
    }
}

impl OptionalStorageBaseIsize {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalDestructBaseTrue::<isize>::with_in_place_t_usize(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalStorageBaseAllocationSite {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self {
            base: OptionalDestructBaseTrue::<TNode<AllocationSite>>::with_in_place_t_heap_object(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl OptionalStorageBaseCodeStubArguments {
    #[inline]
    pub unsafe fn __construct_function(this: *mut Self, __args: *mut Function, __args_2: *mut TorqueStructArguments) {
        __construct_at_code_stub_arguments(&raw mut (*this).base.__val, __args, __args_2);
        (*this).base.__engaged = true;
    }
}

impl __optional_copy_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalStorageBaseIsize::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_base<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: OptionalStorageBaseAllocationSite::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl OptionalMoveBaseIsize {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_base::<isize>::with_in_place_t_and__usize(p1, p2), _of: std::marker::PhantomData }
    }
}

impl OptionalMoveBaseAllocationSite {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self {
            base: __optional_copy_base::<TNode<AllocationSite>>::with_in_place_t_and__in_place_t(p1, p2),
            _of: std::marker::PhantomData,
        }
    }
}

impl __optional_copy_assign_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: OptionalMoveBaseIsize::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_copy_assign_base<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: OptionalMoveBaseAllocationSite::with_in_place_t_and__in_place_t(p1, p2) }
    }
}

impl __optional_move_assign_base<isize> {
    #[inline]
    pub unsafe fn with_in_place_t_and__usize(p1: in_place_t, p2: usize) -> Self {
        Self { base: __optional_copy_assign_base::<isize>::with_in_place_t_and__usize(p1, p2) }
    }
}

impl __optional_move_assign_base<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn with_in_place_t_and__in_place_t(
        p1: in_place_t,
        p2: *mut CodeAssemblerCheckedNode<HeapObject, true>,
    ) -> Self {
        Self { base: __optional_copy_assign_base::<TNode<AllocationSite>>::with_in_place_t_and__in_place_t(p1, p2) }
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
    pub unsafe fn from_v_usize(__v: usize) -> Self {
        Self { base: __optional_move_assign_base::<isize>::with_in_place_t_and__usize(IN_PLACE, __v) }
    }
}

impl optional<TNode<AllocationSite>> {
    #[inline]
    pub unsafe fn from_v_heap_object(__v: *mut CodeAssemblerCheckedNode<HeapObject, true>) -> Self {
        Self {
            base: __optional_move_assign_base::<TNode<AllocationSite>>::with_in_place_t_and__in_place_t(IN_PLACE, __v),
        }
    }
}

impl optional<CodeStubArguments> {
    #[inline]
    pub unsafe fn emplace_function(
        this: *mut Self,
        __args: *mut *mut Function,
        __args_2: *mut TorqueStructArguments,
    ) -> *mut CodeStubArguments {
        OptionalDestructBaseTrue::<CodeStubArguments>::reset(&raw mut (*this).base.base.base.base.base.base);
        OptionalStorageBaseCodeStubArguments::__construct_function(
            &raw mut (*this).base.base.base.base.base,
            *__args,
            __args_2,
        );
        OptionalStorageBaseCodeStubArguments::__get_2(&raw mut (*this).base.base.base.base.base)
    }
}

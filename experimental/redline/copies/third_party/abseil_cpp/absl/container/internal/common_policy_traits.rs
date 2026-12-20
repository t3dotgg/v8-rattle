// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// From third_party/abseil-cpp/absl/container/internal/common_policy_traits.h

use crate::experimental::redline::copies::lib::__memory::allocator::{
    allocator_8b30, allocator_Binding_ptr, allocator_const_Binding_ptr, allocator_const_Node_ptr, allocator_f0e1,
    allocator_pair_const_Node_ptr_Node_ptr,
};
use crate::experimental::redline::copies::lib::__new::launder::{
    launder_Binding_ptr, launder_const_Binding_ptr, launder_const_Node_ptr, launder_string_view,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_Node_ptr_7c215, pair_const_Scope_ptr_e19f, pair_const_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::lib::tuple::tuple_Scope_ptr_ref;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy_Scope_ptr_52c5, FlatHashMapPolicy_const_Node_ptr_Node_ptr,
    FlatHashMapPolicy_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::{
    FlatHashSetPolicy_Binding_ptr, FlatHashSetPolicy_const_Binding_ptr, FlatHashSetPolicy_const_Node_ptr,
    FlatHashSetPolicy_string_view,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_Scope_ptr_c694, map_slot_type_const_Node_ptr_Node_ptr, map_slot_type_string_view_Binding_ptr,
};
use crate::experimental::redline::fast::ast::Node;
use crate::experimental::redline::fast::scope::Binding;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple;
use crate::src::copies::lib::__memory::allocator::allocator_string_view;

// Defines how slots are initialized/destroyed/moved.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_517e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_53d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1230 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_0c7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string_view {
    pub _empty: u8,
}

impl common_policy_traits_517e {
    // PRECONDITION: `slot` is UNINITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    #[inline]
    pub unsafe fn construct_57df(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        args: *const *mut Node,
        args_4: *mut *mut Node,
    ) {
        FlatHashMapPolicy_const_Node_ptr_Node_ptr::construct_53dc(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_53d9 {
    #[inline]
    pub unsafe fn construct_c963(
        alloc_: *mut allocator_8b30,
        slot: *mut map_slot_type_Scope_ptr_c694,
        args: *const piecewise_construct_t,
        args_4: *mut tuple_Scope_ptr_ref,
        args_5: *mut tuple,
    ) {
        FlatHashMapPolicy_Scope_ptr_52c5::construct_88a5(alloc_, slot, args, args_4, args_5);
    }
}

impl common_policy_traits_1230 {
    #[inline]
    pub unsafe fn construct_143f(
        alloc_: *mut allocator_f0e1,
        slot: *mut map_slot_type_string_view_Binding_ptr,
        args: *const string_view,
        args_4: *mut *mut Binding,
    ) {
        FlatHashMapPolicy_string_view_Binding_ptr::construct_e2f6(alloc_, slot, args, args_4);
    }
}

impl common_policy_traits_0c7d {
    #[inline]
    pub unsafe fn construct_d32f(
        alloc_: *mut allocator_const_Binding_ptr,
        slot: *mut *const Binding,
        args: *mut Binding,
    ) {
        FlatHashSetPolicy_const_Binding_ptr::construct_a9ef(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn construct_2422(alloc_: *mut allocator_const_Node_ptr, slot: *mut *const Node, args: *mut Node) {
        FlatHashSetPolicy_const_Node_ptr::construct_cdfe(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn construct_519e(alloc_: *mut allocator_Binding_ptr, slot: *mut *mut Binding, args: *mut Binding) {
        FlatHashSetPolicy_Binding_ptr::construct_f364(alloc_, slot, args);
    }
}

impl common_policy_traits_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn construct_3fc1(alloc_: *mut allocator_string_view, slot: *mut string_view, args: string_view) {
        FlatHashSetPolicy_string_view::construct_d739(alloc_, slot, args);
    }

    #[inline]
    pub unsafe fn construct_1b19(alloc_: *mut allocator_string_view, slot: *mut string_view, args: string_view) {
        FlatHashSetPolicy_string_view::construct_0180(alloc_, slot, args);
    }
}

impl common_policy_traits_53d9 {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is UNINITIALIZED
    // Returns std::true_type in case destroy is trivial.
    #[inline]
    pub unsafe fn destroy_3cd0(alloc_: *mut allocator_8b30, slot: *mut map_slot_type_Scope_ptr_c694) -> false_type {
        FlatHashMapPolicy_Scope_ptr_52c5::destroy_7434(alloc_, slot)
    }
}

impl common_policy_traits_517e {
    // Transfers the `old_slot` to `new_slot`. Any memory allocated by the
    // allocator inside `old_slot` to `new_slot` can be transferred.
    //
    // OPTIONAL: defaults to:
    //
    //     clone(new_slot, std::move(*old_slot));
    //     destroy(old_slot);
    //
    // PRECONDITION: `new_slot` is UNINITIALIZED and `old_slot` is INITIALIZED
    // POSTCONDITION: `new_slot` is INITIALIZED and `old_slot` is
    //                UNINITIALIZED
    #[inline]
    pub unsafe fn transfer_216d(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        old_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) {
        Self::transfer_impl_86a9(alloc_, new_slot, old_slot, common_policy_traits_517e_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_53d9 {
    #[inline]
    pub unsafe fn transfer_960b(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type_Scope_ptr_c694,
        old_slot: *mut map_slot_type_Scope_ptr_c694,
    ) {
        Self::transfer_impl_e428(alloc_, new_slot, old_slot, common_policy_traits_53d9_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_1230 {
    #[inline]
    pub unsafe fn transfer_6e6a(
        alloc_: *mut allocator_f0e1,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
    ) {
        Self::transfer_impl_1ae7(alloc_, new_slot, old_slot, common_policy_traits_1230_Rank2 { _empty: 0 });
    }
}

impl common_policy_traits_0c7d {
    #[inline]
    pub unsafe fn transfer_allocator_const_Binding_ptr(
        alloc_: *mut allocator_const_Binding_ptr,
        new_slot: *mut *const Binding,
        old_slot: *mut *const Binding,
    ) {
        Self::transfer_impl_allocator_const_Binding_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_0c7d_Rank2 { _empty: 0 } as *mut common_policy_traits_0c7d_Rank2
                as *mut common_policy_traits_0c7d_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_const_Node_ptr(
        alloc_: *mut allocator_const_Node_ptr,
        new_slot: *mut *const Node,
        old_slot: *mut *const Node,
    ) {
        Self::transfer_impl_allocator_const_Node_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_allocator_Binding_ptr(
        alloc_: *mut allocator_Binding_ptr,
        new_slot: *mut *mut Binding,
        old_slot: *mut *mut Binding,
    ) {
        Self::transfer_impl_allocator_Binding_ptr_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank1),
        );
    }
}

impl common_policy_traits_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn transfer_allocator_string_view(
        alloc_: *mut allocator_string_view,
        new_slot: *mut string_view,
        old_slot: *mut string_view,
    ) {
        Self::transfer_impl_allocator_string_view_void(
            alloc_,
            new_slot,
            old_slot,
            *(&mut common_policy_traits_FlatHashSetPolicy_string_view_Rank2 { _empty: 0 }
                as *mut common_policy_traits_FlatHashSetPolicy_string_view_Rank2
                as *mut common_policy_traits_FlatHashSetPolicy_string_view_Rank1),
        );
    }
}

impl common_policy_traits_517e {
    // PRECONDITION: `slot` is INITIALIZED
    // POSTCONDITION: `slot` is INITIALIZED
    // Note: we use remove_const_t so that the two overloads have different args
    // in the case of sets with explicitly const value_types.
    #[inline]
    pub unsafe fn element_7257(
        slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
    ) -> *mut __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
        FlatHashMapPolicy_const_Node_ptr_Node_ptr::element(slot)
    }
}

impl common_policy_traits_53d9 {
    #[inline]
    pub unsafe fn element_55b1(slot: *mut map_slot_type_Scope_ptr_c694) -> *mut pair_const_Scope_ptr_e19f {
        FlatHashMapPolicy_Scope_ptr_52c5::element(slot)
    }
}

impl common_policy_traits_1230 {
    #[inline]
    pub unsafe fn element_45e1(
        slot: *mut map_slot_type_string_view_Binding_ptr,
    ) -> *mut pair_const_string_view_Binding_ptr {
        FlatHashMapPolicy_string_view_Binding_ptr::element(slot)
    }
}

impl common_policy_traits_0c7d {
    #[inline]
    pub unsafe fn element_4fd1(slot: *mut *const Binding) -> *mut *const Binding {
        FlatHashSetPolicy_const_Binding_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_const_Node_ptr(slot: *mut *const Node) -> *mut *const Node {
        FlatHashSetPolicy_const_Node_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_Binding_ptr(slot: *mut *mut Binding) -> *mut *mut Binding {
        FlatHashSetPolicy_Binding_ptr::element(slot)
    }
}

impl common_policy_traits_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn element_FlatHashSetPolicy_string_view(slot: *mut string_view) -> *mut string_view {
        FlatHashSetPolicy_string_view::element(slot)
    }

    #[inline]
    pub unsafe fn transfer_uses_memcpy() -> bool { true }
}

impl common_policy_traits_0c7d {
    // Returns true if destroy is trivial and can be omitted.
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_const_Binding_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_const_Node_ptr() -> bool { true }
}

impl common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn destroy_is_trivial_allocator_Binding_ptr() -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_0c7d_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string_view_Rank1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_517e_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_53d9_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_1230_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_0c7d_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct common_policy_traits_FlatHashSetPolicy_string_view_Rank2 {
    pub _empty: u8,
}

impl common_policy_traits_517e {
    // Use auto -> decltype as an enabler.
    // P::transfer returns std::true_type if transfer uses memcpy (e.g. in
    // node_slot_policy).
    #[inline]
    pub unsafe fn transfer_impl_86a9(
        alloc_: *mut allocator_pair_const_Node_ptr_Node_ptr,
        new_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        old_slot: *mut map_slot_type_const_Node_ptr_Node_ptr,
        p4: common_policy_traits_517e_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_const_Node_ptr_Node_ptr::transfer_fa57(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_53d9 {
    #[inline]
    pub unsafe fn transfer_impl_e428(
        alloc_: *mut allocator_8b30,
        new_slot: *mut map_slot_type_Scope_ptr_c694,
        old_slot: *mut map_slot_type_Scope_ptr_c694,
        p4: common_policy_traits_53d9_Rank2,
    ) -> false_type {
        FlatHashMapPolicy_Scope_ptr_52c5::transfer_62b8(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_1230 {
    #[inline]
    pub unsafe fn transfer_impl_1ae7(
        alloc_: *mut allocator_f0e1,
        new_slot: *mut map_slot_type_string_view_Binding_ptr,
        old_slot: *mut map_slot_type_string_view_Binding_ptr,
        p4: common_policy_traits_1230_Rank2,
    ) -> true_type {
        FlatHashMapPolicy_string_view_Binding_ptr::transfer_8e34(alloc_, new_slot, old_slot)
    }
}

impl common_policy_traits_0c7d {
    // This overload returns true_type for the trait below.
    // The conditional_t is to make the enabler type dependent.
    #[inline]
    pub unsafe fn transfer_impl_allocator_const_Binding_ptr_void(
        p1: *mut allocator_const_Binding_ptr,
        new_slot: *mut *const Binding,
        old_slot: *mut *const Binding,
        p4: common_policy_traits_0c7d_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_const_Binding_ptr(Self::element_4fd1(new_slot)).write_unaligned(*Self::element_4fd1(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_const_Node_ptr {
    #[inline]
    pub unsafe fn transfer_impl_allocator_const_Node_ptr_void(
        p1: *mut allocator_const_Node_ptr,
        new_slot: *mut *const Node,
        old_slot: *mut *const Node,
        p4: common_policy_traits_FlatHashSetPolicy_const_Node_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_const_Node_ptr(Self::element_FlatHashSetPolicy_const_Node_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_const_Node_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_Binding_ptr {
    #[inline]
    pub unsafe fn transfer_impl_allocator_Binding_ptr_void(
        p1: *mut allocator_Binding_ptr,
        new_slot: *mut *mut Binding,
        old_slot: *mut *mut Binding,
        p4: common_policy_traits_FlatHashSetPolicy_Binding_ptr_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        launder_Binding_ptr(Self::element_FlatHashSetPolicy_Binding_ptr(new_slot))
            .write_unaligned(*Self::element_FlatHashSetPolicy_Binding_ptr(old_slot));
        true_type { _empty: 0 }
    }
}

impl common_policy_traits_FlatHashSetPolicy_string_view {
    #[inline]
    pub unsafe fn transfer_impl_allocator_string_view_void(
        p1: *mut allocator_string_view,
        new_slot: *mut string_view,
        old_slot: *mut string_view,
        p4: common_policy_traits_FlatHashSetPolicy_string_view_Rank1,
    ) -> true_type {
        // TODO(b/247130232): remove casts after fixing warnings.
        // TODO(b/251814870): remove casts after fixing warnings.
        rt::memcpy_inline(
            launder_string_view(Self::element_FlatHashSetPolicy_string_view(new_slot)) as *mut rt::c_void,
            Self::element_FlatHashSetPolicy_string_view(old_slot) as *const rt::c_void,
            size_of::<string_view>(),
        );
        true_type { _empty: 0 }
    }
}

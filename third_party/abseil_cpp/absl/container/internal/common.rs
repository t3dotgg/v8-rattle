// Copyright 2018 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/common.h

use std::marker::PhantomData;
use crate::lib::memory::{ConstructAtChunkSourceChunk, Destroy, allocator};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::utility::pair;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::maglev::maglev_code_generator::{GapMoveTargets, GapMoveTargetsRegister};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicy;
use crate::third_party::abseil_cpp::absl::container::internal::common_policy_traits::common_policy_traits;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_policy_traits::hash_policy_traits;
use rt::{Place as _, Ptr, Text as _};

/// The node_handle concept from C++17.
/// We specialize node_handle for sets and maps. node_handle_base holds the
/// common API of both.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle_base<T> {
    pub alloc_: optional_3<allocator<pair<i32, T>>>,
    pub slot_space: rt::Room<map_slot_type<i32, T>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct transfer_tag_t<PolicyTraits, Alloc> {
    pub _empty: u8,
    pub _of: PhantomData<(PolicyTraits, Alloc)>,
}

impl<T: Copy> node_handle_base<T> {
    #[inline]
    pub unsafe fn new() -> Self { Self { alloc_: optional_3::new(), slot_space: rt::bit_cast([0u8; 48]) } }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        pair<i32, T>: Destroy + Destroy,
    {
        self.dispose();
    }

    #[inline]
    pub unsafe fn empty(&self) -> bool { !self.alloc_.to_bool() }

    #[inline]
    pub unsafe fn construct(
        &self,
        p1: transfer_tag_t<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>,
        a: allocator<pair<i32, T>>,
        s: Ptr<map_slot_type<i32, T>>,
    ) where
        Ptr<pair<i32, T>>: ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>,
        pair<i32, T>: Destroy + Destroy,
    {
        self.m().alloc_ = optional_3::from_value_2(a);
        *self.slot_space.p().cast::<[u8; 48]>().m() = [0; 48];
        common_policy_traits::<FlatHashMapPolicy<i32, T>>::transfer_ptr::<pair<i32, T>, 0, 0>(
            self.alloc(),
            self.slot(),
            s,
        );
    }

    #[inline]
    pub unsafe fn dispose(&self)
    where
        pair<i32, T>: Destroy + Destroy,
    {
        if !self.empty() {
            common_policy_traits::<FlatHashMapPolicy<i32, T>>::destroy(self.alloc(), self.slot());
            self.reset();
        }
    }

    #[inline]
    pub unsafe fn reset(&self) { self.alloc_.assign(NULLOPT); }

    #[inline]
    pub unsafe fn slot(&self) -> Ptr<map_slot_type<i32, T>> { self.slot_space.p().cast() }

    #[inline]
    pub unsafe fn alloc(&self) -> Ptr<allocator<pair<i32, T>>> { self.alloc_.deref_mut_2() }
}

pub type transfer_tag_t_2 = transfer_tag_t<
    hash_policy_traits<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>,
    allocator<pair<i32, GapMoveTargets<Register>>>,
>;

pub type transfer_tag_t_3 = transfer_tag_t<
    hash_policy_traits<FlatHashMapPolicy<i32, GapMoveTargetsRegister>>,
    allocator<pair<i32, GapMoveTargetsRegister>>,
>;

pub type transfer_tag_t_4 = transfer_tag_t<
    hash_policy_traits<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>,
    allocator<pair<i32, GapMoveTargets<XMMRegister>>>,
>;

/// For maps.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct node_handle<T> {
    pub base: node_handle_base<T>,
}

rt::derives!([T: Copy] node_handle<T>, base: node_handle_base<T>);

impl<T: Copy> node_handle<T> {
    #[inline]
    pub unsafe fn construct(
        &self,
        p1: transfer_tag_t<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>>,
        p2: allocator<pair<i32, T>>,
        p3: Ptr<map_slot_type<i32, T>>,
    ) where
        Ptr<pair<i32, T>>: ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>,
        pair<i32, T>: Destroy + Destroy,
    {
        node_handle_base::<T>::construct(self, p1, p2, p3);
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        pair<i32, T>: Destroy + Destroy,
    {
        node_handle_base::<T>::destroy(self);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: node_handle_base::new() } }

    #[inline]
    pub unsafe fn mapped(&self) -> Ptr<T> {
        hash_policy_traits::value(common_policy_traits::<FlatHashMapPolicy<i32, T>>::element::<
            _,
            pair<i32, T>,
            FlatHashMapPolicy<i32, T>,
        >(self.slot()))
    }
}

impl<T: Copy> rt::Destroy for node_handle<T>
where
    pair<i32, T>: Destroy + Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut node_handle<T>) { node_handle::<T>::destroy(&*this) }
}

/// Provide access to non-public node-handle functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonAccess {
    pub _empty: u8,
}

impl CommonAccess {
    #[inline]
    pub unsafe fn transfer<T: Copy>(
        ret: Ptr<node_handle<T>>,
        args: allocator<pair<i32, T>>,
        args_2: Ptr<map_slot_type<i32, T>>,
    ) where
        Ptr<pair<i32, T>>: ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>
            + ConstructAtChunkSourceChunk<Ptr<pair<i32, T>>, pair<i32, T>, 0, 0, false>,
        pair<i32, T>: Destroy + Destroy,
    {
        ret.construct(
            transfer_tag_t::<hash_policy_traits<FlatHashMapPolicy<i32, T>>, allocator<pair<i32, T>>> {
                _empty: 0,
                _of: PhantomData,
            },
            args,
            args_2,
        );
    }
}

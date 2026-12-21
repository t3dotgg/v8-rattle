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
// From third_party/abseil-cpp/absl/container/internal/container_memory.h

use std::marker::PhantomData;
use crate::lib::set::SetItem;
use crate::lib::utility::pair;
use crate::src::base::hashing::hash;
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashElement, HashElementUsize, HashKeyItem, HashKeyUsizePair, type_erased_deref_and_apply_to_slot_fn,
};
use rt::{Place as _, Ptr, Text as _};

impl HashElementUsize {
    #[inline]
    pub unsafe fn call(
        &self,
        key: Ptr<pair<usize, Ptr<Symbol>>>,
        p2: Ptr<pair<usize, Ptr<Symbol>>>,
        p3: Ptr<SetItem>,
    ) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<pair<usize, Ptr<Symbol>>> { _empty: 0, _of: PhantomData }.call_usize(key) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_usize(&self, key: Ptr<pair<usize, Ptr<Symbol>>>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<pair<usize, Ptr<Symbol>>> { _empty: 0, _of: PhantomData }.call_usize(key) ^ self.seed
    }
}

impl HashElement<hash<Item>, false, 8> {
    #[inline]
    pub unsafe fn call(&self, key: Ptr<Item>, p2: Ptr<Item>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: PhantomData }.call_3(key) ^ self.seed
    }

    #[inline]
    pub unsafe fn call_item(&self, key: Ptr<Item>) -> usize {
        // NOLINTNEXTLINE(clang-diagnostic-sign-conversion)
        hash::<Item> { _empty: 0, _of: PhantomData }.call_3(key) ^ self.seed
    }
}

impl HashKeyUsizePair {
    #[inline]
    pub unsafe fn call_usize(&self, seed: usize) -> usize {
        HashElementUsize::new(hash::<pair<usize, Ptr<Symbol>>> { _empty: 0, _of: PhantomData }, seed)
            .call_usize(self.key.p())
    }

    pub unsafe fn get_hash_plain_usize_pair(p0: *mut rt::c_void, p1: usize) -> usize {
        Self::get_hash(Ptr::new(p0), p1)
    }
}

impl HashKeyItem {
    pub unsafe fn get_hash_plain_item(p0: *mut rt::c_void, p1: usize) -> usize { Self::get_hash(Ptr::new(p0), p1) }
}

pub unsafe fn type_erased_deref_and_apply_to_slot_fn_plain_usize(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_deref_and_apply_to_slot_fn::<pair<usize, Ptr<Symbol>>>(Ptr::new(p0), Ptr::new(p1), p2)
}

pub unsafe fn type_erased_deref_and_apply_to_slot_fn_plain_item(
    p0: *const rt::c_void,
    p1: *mut rt::c_void,
    p2: usize,
) -> usize {
    type_erased_deref_and_apply_to_slot_fn::<Item>(Ptr::new(p0), Ptr::new(p1), p2)
}

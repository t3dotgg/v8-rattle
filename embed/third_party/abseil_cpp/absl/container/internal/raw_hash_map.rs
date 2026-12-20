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
// From third_party/abseil-cpp/absl/container/internal/raw_hash_map.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/raw_hash_map.rs, or alone.

use super::*;
use crate::lib::utility::pair_2;

impl<T: Copy> raw_hash_map<T> {
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *mut U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<W, X>, (), Z>
            + EmplaceAt<W, X, tuple_1_2<*mut U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<W, X>, V>,
        *mut U: ForwardAsTuple<tuple_1_2<*mut U>, Y>,
    {
        Self::try_emplace_impl::<U, V, W, X, Y, Z>(this, k)
    }

    #[inline]
    pub unsafe fn try_emplace_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *const U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<U, W>, X, Z>
            + EmplaceAt<U, W, tuple_1<*const U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<U, W>, V>,
    {
        Self::try_emplace_impl_2::<U, V, W, X, Y, Z>(this, k)
    }

    #[inline]
    pub unsafe fn index_flat_hash_map_policy<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        key: *const U,
    ) -> *mut V
    where
        T: UncheckedDeref<W, U, V>
            + FindOrPrepareInsert<U, map_slot_type<U, V>, (), X>
            + EmplaceAt<U, V, tuple_1<*const U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<U, V>, W>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<U, V>(<T as UncheckedDeref<W, U, V>>::unchecked_deref(
            Self::try_emplace_2::<U, W, V, (), (), X>(this, key).first,
        ))
    }

    #[inline]
    pub unsafe fn try_emplace_impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *mut U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<W, X>, (), Z>
            + EmplaceAt<W, X, tuple_1_2<*mut U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<W, X>, V>,
        *mut U: ForwardAsTuple<tuple_1_2<*mut U>, Y>,
    {
        let res = <T as FindOrPrepareInsert<U, map_slot_type<W, X>, (), Z>>::find_or_prepare_insert(this as *mut T, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            <T as EmplaceAt<W, X, tuple_1_2<*mut U>, tuple_0>>::emplace_at(
                this as *mut T,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut <*mut U as ForwardAsTuple<tuple_1_2<*mut U>, Y>>::forward_as_tuple(k),
                &mut forward_as_tuple(),
            );
        }
        pair::with_u1(
            <T as NonIterableIteratorAtSlot<map_slot_type<W, X>, V>>::non_iterable_iterator_at_slot(
                this as *mut T,
                res.first,
            ),
            res.second,
        )
    }

    #[inline]
    pub unsafe fn try_emplace_impl_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *const U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<U, W>, X, Z>
            + EmplaceAt<U, W, tuple_1<*const U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<U, W>, V>,
    {
        let res = <T as FindOrPrepareInsert<U, map_slot_type<U, W>, X, Z>>::find_or_prepare_insert(this as *mut T, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // This is expensive to compile, so only use it as a last resort.
            <T as EmplaceAt<U, W, tuple_1<*const U>, tuple_0>>::emplace_at(
                this as *mut T,
                res.first,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const U, tuple_1<*const U>>(k),
                &mut forward_as_tuple(),
            );
        }
        pair::with_u1(
            <T as NonIterableIteratorAtSlot<map_slot_type<U, W>, V>>::non_iterable_iterator_at_slot(
                this as *mut T,
                res.first,
            ),
            res.second,
        )
    }
}

pub type RawHashMapString =
    raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<string, pair_2<Option<unsafe extern "C" fn()>>>>>;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    TryEmplace<
        T,
        RawHashSetIteratorZoneAllocator<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>, map_slot_type<U, V>>,
        Y,
    > for raw_hash_map<raw_hash_set<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>>>
where
    raw_hash_set<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>>: FindOrPrepareInsertSmall<T, map_slot_type<U, V>, ()>
        + EmplaceAt<U, V, tuple_1_2<*mut T>, tuple_0>
        + ToSlot<map_slot_type<U, V>>,
    *mut T: ForwardAsTuple<tuple_1_2<*mut T>, Y>,
    HashElement<W, true, 0>: Call<T, T>,
    EqualElement<T, X>: CallWith2Args<U, *const U, V, bool, U, *const U, *mut V, (), ()>,
    FlatHashMapPolicy<U, V>: Value_2<W, X, ZoneAllocator<pair<U, V>>>,
    FunctionRef<unsafe fn(usize, usize) -> usize>:
        function_ref::New<*mut HashKey<W, T, true, 0>, HashKey<W, T, true, 0>>,
{
    #[inline(always)]
    unsafe fn try_emplace(
        this: *mut Self,
        k: *mut T,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>, map_slot_type<U, V>>,
        bool,
    > {
        raw_hash_map::<raw_hash_set<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>>>::try_emplace::<
            T,
            RawHashSetIteratorZoneAllocator<
                FlatHashMapPolicy<U, V>,
                W,
                X,
                ZoneAllocator<pair<U, V>>,
                map_slot_type<U, V>,
            >,
            U,
            V,
            Y,
            FlatHashMapPolicyBase,
        >(this, k)
    }
}

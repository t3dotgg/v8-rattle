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

use crate::lib::absl::functional::function_ref;
use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::lib::functional::equal_to;
use crate::lib::memory::ConstructAt;
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair, piecewise_construct_t};
use crate::src::handles::handles::Handle;
use crate::src::maglev::maglev_kna_map::ForwardAsTuple;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{FlatHashMapPolicy, FlatHashMapPolicyBase};
use crate::third_party::abseil_cpp::absl::container::flat_hash_set::{Destroy, New, NewMove};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    Call, CallWith2Args, EqualElement, HashElement, HashKey, map_slot_type,
};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    CommonFields, CreateDefault, FindOrPrepareInsertSmall, POf, RawHashSetIteratorZoneAllocator, ToSlot, Value_2,
    raw_hash_set_2, raw_hash_set_const_iterator, raw_hash_set_iterator,
};
use crate::third_party::abseil_cpp::absl::hash::internal::hash::Hash;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::FlatHashMapPolicyMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::MapSlotTypeMoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::RawHashSetIteratorRegexp;
#[cfg(feature = "unittests")]
use crate::third_party::fuzztest::src::fuzztest::internal::any::MoveOnlyAny;
#[cfg(feature = "unittests")]
use crate::third_party::re2::src::re2::regexp::Regexp;
#[cfg(feature = "v8")]
use crate::imports::throw_std_out_of_range;
#[cfg(feature = "v8")]
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::snapshot_table::SnapshotTableSnapshot;
#[cfg(feature = "v8")]
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_code_generator::GapMoveTargets;
#[cfg(feature = "v8")]
use crate::src::maglev::maglev_ir::ValueNode;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::profiler::heap_snapshot_generator::HeapEntry;
#[cfg(feature = "v8")]
use crate::src::zone::zone_allocator::ZoneAllocator;
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::{HashEqEq, HashEqHash};
#[cfg(feature = "v8")]
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetIteratorHeapObjectHeaderHeapEntry, raw_hash_set,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string_view::string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct raw_hash_map<T> {
    pub base: T,
}

impl<T: Copy> raw_hash_map<T> {
    #[inline]
    pub unsafe fn new_move<const N: bool, U: Copy, V: Copy, W: Copy>(other: *mut Self) -> Self
    where
        T: NewMove<N, U, V, W, false>,
    {
        Self { base: <T as NewMove<N, U, V, W, false>>::new_move(other as *mut T) }
    }

    #[inline]
    pub unsafe fn destroy<const N: u32>(this: *mut Self)
    where
        T: Destroy<N>,
    {
        <T as Destroy<N>>::destroy(this as *mut T);
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        T: AssignMove,
    {
        <T as AssignMove>::assign_move(this as *mut T, other as *mut T);
        this
    }

    #[inline]
    pub unsafe fn new<const N: bool>() -> Self
    where
        T: New<N>,
    {
        Self { base: <T as New<N>>::new() }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// All `try_emplace()` overloads make the same guarantees regarding rvalue
    /// arguments as `std::unordered_map::try_emplace()`, namely that these
    /// functions will not move from rvalue arguments if insertions do not happen.
    #[inline]
    pub unsafe fn try_emplace<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *mut U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<W, X>, (), Y>
            + EmplaceAt<W, X, tuple_1_2<*mut U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<W, X>, V>,
        *mut U: ForwardAsTuple<tuple_1_2<*mut U>, Z>,
    {
        Self::try_emplace_impl::<U, V, W, X, Y, Z>(this, k)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_emplace_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        k: *const U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<U, W>, X, Y>
            + EmplaceAt<U, W, tuple_1<*const U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<U, W>, V>,
    {
        Self::try_emplace_impl_2::<U, V, W, X, Y>(this, k)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn at_mut<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy>(
        this: *mut Self,
        key: *const U,
    ) -> *mut V
    where
        T: Find<U, W, X, Y, Z> + UncheckedEquals<W> + End<W> + UncheckedDeref<W, T2, V>,
    {
        let it = <T as Find<U, W, X, Y, Z>>::find(this as *mut T, key);
        if <T as UncheckedEquals<W>>::unchecked_equals(it, <T as End<W>>::end(this as *mut T)) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value_mut::<T2, V>(<T as UncheckedDeref<W, T2, V>>::unchecked_deref(it))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn at<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *const Self, key: *const U) -> *const V
    where
        T: FindInstruction<U, W, X, (), Y>
            + UncheckedEqualsConstIterator<W>
            + End_2<W>
            + UncheckedDerefConstIterator<W, U, V>,
    {
        let it = <T as FindInstruction<U, W, X, (), Y>>::find(this as *const T, key);
        if <T as UncheckedEqualsConstIterator<W>>::unchecked_equals(it, <T as End_2<W>>::end(this as *const T)) {
            throw_std_out_of_range(c"absl::container_internal::raw_hash_map<>::at".as_ptr());
        }
        FlatHashMapPolicyBase::value::<U, V>(<T as UncheckedDerefConstIterator<W, U, V>>::unchecked_deref(it))
    }

    #[inline]
    pub unsafe fn index<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(this: *mut Self, key: *mut U) -> *mut V
    where
        T: UncheckedDeref<X, W, V>,
        Self: TryEmplace<U, X, Y>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<W, V>(<T as UncheckedDeref<X, W, V>>::unchecked_deref(
            <Self as TryEmplace<U, X, Y>>::try_emplace(this, key).first,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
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
            Self::try_emplace_2::<U, W, V, (), X>(this, key).first,
        ))
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_emplace_impl<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        k: *mut U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<W, X>, (), Y>
            + EmplaceAt<W, X, tuple_1_2<*mut U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<W, X>, V>,
        *mut U: ForwardAsTuple<tuple_1_2<*mut U>, Z>,
    {
        let res = <T as FindOrPrepareInsert<U, map_slot_type<W, X>, (), Y>>::find_or_prepare_insert(this as *mut T, k);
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
                &mut <*mut U as ForwardAsTuple<tuple_1_2<*mut U>, Z>>::forward_as_tuple(k),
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn try_emplace_impl_2<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        k: *const U,
    ) -> pair<V, bool>
    where
        T: FindOrPrepareInsert<U, map_slot_type<U, W>, X, Y>
            + EmplaceAt<U, W, tuple_1<*const U>, tuple_0>
            + NonIterableIteratorAtSlot<map_slot_type<U, W>, V>,
    {
        let res = <T as FindOrPrepareInsert<U, map_slot_type<U, W>, X, Y>>::find_or_prepare_insert(this as *mut T, k);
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

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, Params0: Copy, Params1: Copy>
    raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn construct<const N: bool>(
        this: *mut Self,
        p1: usize,
        p2: Params0,
        p3: Params1,
        p4: ZoneAllocator<pair<T, U>>,
    ) where
        CommonFields: CreateDefault<N>,
        FlatHashMapPolicy<T, U>: Value_2<Params0, Params1, ZoneAllocator<pair<T, U>>>,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>::construct_with_reservation_size::<N, map_slot_type<T, U>>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, Params0, Params1, ZoneAllocator<pair<T, U>>>, p1, p2, p3, p4);
    }
}

impl<T: Copy, U: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, U>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self) {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::destroy_2::<8, 4>(
            this as *mut raw_hash_set_2<FlatHashMapPolicy<T, U>>,
        );
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        raw_hash_set_2<FlatHashMapPolicy<T, U>>: POf,
    {
        raw_hash_set_2::<FlatHashMapPolicy<T, U>>::destroy(this as *mut raw_hash_set_2<FlatHashMapPolicy<T, U>>);
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapI32 = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<Register>>>>;

#[cfg(feature = "v8")]
pub type RawHashMapI32_2 = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<i32, GapMoveTargets<XMMRegister>>>>;

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>: POf,
    {
        raw_hash_set::<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>::destroy(
            this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, Hash<T>, equal_to<T>, ZoneAllocator<pair<T, U>>>,
        );
    }
}

#[cfg(feature = "v8")]
pub type RawHashMapU32 = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<u32, SnapshotTableSnapshot<*mut ValueNode>>>>;

#[cfg(feature = "v8")]
pub type RawHashMapUsize = raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<usize, Handle<HeapNumber>>>>;

pub trait AssignMove: Sized {
    unsafe fn assign_move(this: *mut Self, that: *mut Self) -> *mut Self;
}

#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    raw_hash_map<raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>>
{
    #[inline]
    pub unsafe fn insert_or_assign<V: Copy>(
        this: *mut Self,
        k: *mut V,
        v: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<V, V>,
        EqualElement<V, HashEqEq<T>>: CallWith2Args<T, *const T, U, bool, T, *const T, *mut U, (), ()>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<HashEqHash<T>, V, true, 0>, HashKey<HashEqHash<T>, V, true, 0>>,
        *mut pair<T, U>: ConstructAt<V, U, *mut V, *mut U> + ConstructAt<V, U, *mut V, *mut U>,
    {
        Self::insert_or_assign_impl::<V>(this, k, v)
    }

    #[inline]
    pub unsafe fn try_emplace_ptr_ref<Args0: Copy>(
        this: *mut Self,
        k: *mut T,
        args: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<T, T>,
        EqualElement<T, HashEqEq<T>>: CallWith2Args<T, *const T, U, bool, T, *const T, *mut U, (), ()>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<HashEqHash<T>, T, true, 0>, HashKey<HashEqHash<T>, T, true, 0>>,
        *mut pair<T, U>: ConstructAt<T, U, *mut T, Args0> + ConstructAt<T, U, *mut T, Args0>,
    {
        Self::try_emplace_impl_ptr_ref::<Args0>(this, k, args)
    }

    #[inline]
    pub unsafe fn insert_or_assign_impl<V: Copy>(
        this: *mut Self,
        k: *mut V,
        v: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<V, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<V, V>,
        EqualElement<V, HashEqEq<T>>: CallWith2Args<T, *const T, U, bool, T, *const T, *mut U, (), ()>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<HashEqHash<T>, V, true, 0>, HashKey<HashEqHash<T>, V, true, 0>>,
        *mut pair<T, U>: ConstructAt<V, U, *mut V, *mut U> + ConstructAt<V, U, *mut V, *mut U>,
    {
        let res = raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::find_or_prepare_insert::<V, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, k);
        if res.second {
            raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::emplace_at::<
                *mut V,
                U,
                *mut V,
                *mut U,
            >(
                this as *mut raw_hash_set<
                    FlatHashMapPolicy<T, U>,
                    HashEqHash<T>,
                    HashEqEq<T>,
                    ZoneAllocator<pair<T, U>>,
                >,
                res.first,
                k,
                v,
            );
        } else {
            *FlatHashMapPolicyBase::value_mut::<T, U>(FlatHashMapPolicy::<T, U>::element(res.first)) = *v;
        }
        pair::with_u1(raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }

    #[inline]
    pub unsafe fn try_emplace_impl_ptr_ref<Args0: Copy>(
        this: *mut Self,
        k: *mut T,
        args: *mut U,
    ) -> pair<
        RawHashSetIteratorZoneAllocator<
            FlatHashMapPolicy<T, U>,
            HashEqHash<T>,
            HashEqEq<T>,
            ZoneAllocator<pair<T, U>>,
            map_slot_type<T, U>,
        >,
        bool,
    >
    where
        raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>:
            FindOrPrepareInsertSmall<T, map_slot_type<T, U>, ()> + ToSlot<map_slot_type<T, U>>,
        HashElement<HashEqHash<T>, true, 0>: Call<T, T>,
        EqualElement<T, HashEqEq<T>>: CallWith2Args<T, *const T, U, bool, T, *const T, *mut U, (), ()>,
        FlatHashMapPolicy<T, U>: Value_2<HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>,
        FunctionRef<unsafe fn(usize, usize) -> usize>:
            function_ref::New<*mut HashKey<HashEqHash<T>, T, true, 0>, HashKey<HashEqHash<T>, T, true, 0>>,
        *mut pair<T, U>: ConstructAt<T, U, *mut T, Args0> + ConstructAt<T, U, *mut T, Args0>,
    {
        let res = raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::find_or_prepare_insert::<T, map_slot_type<T, U>, (), FlatHashMapPolicyBase>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::emplace_at::<
                *mut T,
                U,
                *mut T,
                Args0,
            >(
                this as *mut raw_hash_set<
                    FlatHashMapPolicy<T, U>,
                    HashEqHash<T>,
                    HashEqEq<T>,
                    ZoneAllocator<pair<T, U>>,
                >,
                res.first,
                k,
                args,
            );
        }
        pair::with_u1(raw_hash_set::<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>::non_iterable_iterator_at_slot::<map_slot_type<T, U>>(this as *mut raw_hash_set<FlatHashMapPolicy<T, U>, HashEqHash<T>, HashEqEq<T>, ZoneAllocator<pair<T, U>>>, res.first), res.second)
    }
}

impl<T: Copy, U: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>> {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn try_emplace_3<K: Copy>(
        this: *mut Self,
        k: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, *mut U>, map_slot_type<T, *mut U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<K, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<K, *mut U, *const K, *mut U> + ConstructAt<K, *mut U, *const K, *mut U>,
    {
        Self::try_emplace_impl_3::<K>(this, k)
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn index_flat_hash_map_policy_2<K: Copy>(this: *mut Self, key: *const K) -> *mut *mut U
    where
        raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<K, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<K, *mut U, *const K, *mut U> + ConstructAt<K, *mut U, *const K, *mut U>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<T, *mut U>(raw_hash_set_2::<FlatHashMapPolicy<T, *mut U>>::unchecked_deref(
            Self::try_emplace_3::<K>(this, key).first,
        ))
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn try_emplace_impl_3<V: Copy>(
        this: *mut Self,
        k: *const V,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, *mut U>, map_slot_type<T, *mut U>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>: FindOrPrepareInsert<V, map_slot_type<T, *mut U>, (), ()>,
        *mut pair<T, *mut U>: ConstructAt<V, *mut U, *const V, *mut U> + ConstructAt<V, *mut U, *const V, *mut U>,
    {
        let res = <raw_hash_set_2<FlatHashMapPolicy<T, *mut U>> as FindOrPrepareInsert<
            V,
            map_slot_type<T, *mut U>,
            (),
            (),
        >>::find_or_prepare_insert(this as *mut raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_2::<FlatHashMapPolicy<T, *mut U>>::emplace_at::<*const V, *mut U, *const V, *mut U>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>,
                res.first,
                k,
                &mut std::ptr::null_mut::<U>(),
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashMapPolicy<T, *mut U>>::non_iterable_iterator_at_slot::<map_slot_type<T, *mut U>>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<T, *mut U>>,
                res.first,
            ),
            res.second,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<K: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<K, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn try_emplace_3(
        this: *mut Self,
        k: *const K,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<K, i32>, map_slot_type<K, i32>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<K, i32>>: FindOrPrepareInsert<K, map_slot_type<K, i32>, (), ()>,
        *mut pair<K, i32>: ConstructAt<K, i32, *const K, i32> + ConstructAt<K, i32, *const K, i32>,
    {
        Self::try_emplace_impl_3(this, k)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn index_flat_hash_map_policy_2(this: *mut Self, key: *const K) -> *mut i32
    where
        raw_hash_set_2<FlatHashMapPolicy<K, i32>>: FindOrPrepareInsert<K, map_slot_type<K, i32>, (), ()>,
        *mut pair<K, i32>: ConstructAt<K, i32, *const K, i32> + ConstructAt<K, i32, *const K, i32>,
    {
        // It is safe to use unchecked_deref here because try_emplace
        // will always return an iterator pointing to a valid item in the table,
        // since it inserts if nothing is found for the given key.
        FlatHashMapPolicyBase::value_mut::<K, i32>(raw_hash_set_2::<FlatHashMapPolicy<K, i32>>::unchecked_deref(
            Self::try_emplace_3(this, key).first,
        ))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<T, i32>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn try_emplace_impl_3(
        this: *mut Self,
        k: *const T,
    ) -> pair<raw_hash_set_iterator<FlatHashMapPolicy<T, i32>, map_slot_type<T, i32>>, bool>
    where
        raw_hash_set_2<FlatHashMapPolicy<T, i32>>: FindOrPrepareInsert<T, map_slot_type<T, i32>, (), ()>,
        *mut pair<T, i32>: ConstructAt<T, i32, *const T, i32> + ConstructAt<T, i32, *const T, i32>,
    {
        let res = <raw_hash_set_2<FlatHashMapPolicy<T, i32>> as FindOrPrepareInsert<
            T,
            map_slot_type<T, i32>,
            (),
            (),
        >>::find_or_prepare_insert(this as *mut raw_hash_set_2<FlatHashMapPolicy<T, i32>>, k);
        if res.second {
            // Try to avoid using std::tuple since that slows compilation.
            // (example: https://godbolt.org/z/nefW93T6K)

            // Trick to avoid unnecessary
            // template instantiations.
            // Common case: operator[]
            // Note: This has a different run-time performance characteristic than
            // the other branches, due to the usage of a temporary object. In the
            // event that this causes problems (such as a performance regression or
            // a stack overflow), this branch should be modified or removed.
            raw_hash_set_2::<FlatHashMapPolicy<T, i32>>::emplace_at::<*const T, i32, *const T, i32>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<T, i32>>,
                res.first,
                k,
                &mut 0,
            );
        }
        pair::with_u1(
            raw_hash_set_2::<FlatHashMapPolicy<T, i32>>::non_iterable_iterator_at_slot::<map_slot_type<T, i32>>(
                this as *mut raw_hash_set_2<FlatHashMapPolicy<T, i32>>,
                res.first,
            ),
            res.second,
        )
    }
}

#[cfg(feature = "v8")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>> as TryEmplace<*const HeapObjectHeader, RawHashSetIteratorHeapObjectHeaderHeapEntry, *const HeapObjectHeader>: try_emplace(this: *mut Self, k: *mut *const HeapObjectHeader) -> pair<RawHashSetIteratorHeapObjectHeaderHeapEntry, bool> = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*const HeapObjectHeader, *mut HeapEntry>>>::try_emplace_heap_object_header);

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>
    TryEmplace<
        T,
        RawHashSetIteratorZoneAllocator<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>, map_slot_type<U, V>>,
        Y,
    > for raw_hash_map<raw_hash_set<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>>>
where
    raw_hash_set<FlatHashMapPolicy<U, V>, W, X, ZoneAllocator<pair<U, V>>>: FindOrPrepareInsertSmall<T, map_slot_type<U, V>, ()>
        + ToSlot<map_slot_type<U, V>>
        + EmplaceAt<U, V, tuple_1_2<*mut T>, tuple_0>,
    HashElement<W, true, 0>: Call<T, T>,
    EqualElement<T, X>: CallWith2Args<U, *const U, V, bool, U, *const U, *mut V, (), ()>,
    FlatHashMapPolicy<U, V>: Value_2<W, X, ZoneAllocator<pair<U, V>>>,
    *mut T: ForwardAsTuple<tuple_1_2<*mut T>, Y>,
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
            FlatHashMapPolicyBase,
            Y,
        >(this, k)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicyMoveOnlyAny>> as TryEmplace<string_view, raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, string_view>: try_emplace(this: *mut Self, k: *mut string_view) -> pair<raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, bool> = Self::try_emplace::<string_view, raw_hash_set_iterator<FlatHashMapPolicyMoveOnlyAny, MapSlotTypeMoveOnlyAny>, string, unique_ptr<MoveOnlyAny, default_delete<MoveOnlyAny>>, (), string_view>);
#[cfg(feature = "unittests")]
rt::forward!(raw_hash_map<raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>> as TryEmplace<*mut Regexp, RawHashSetIteratorRegexp, *mut Regexp>: try_emplace(this: *mut Self, k: *mut *mut Regexp) -> pair<RawHashSetIteratorRegexp, bool> = raw_hash_map::<raw_hash_set_2<FlatHashMapPolicy<*mut Regexp, i32>>>::try_emplace_regexp);

pub trait End<T>: Sized {
    unsafe fn end(this: *mut Self) -> T;
}

pub trait Find<T, U, V, W, X>: Sized {
    unsafe fn find(this: *mut Self, key: *const T) -> U;
}

pub trait UncheckedDeref<T, U, V>: Sized {
    unsafe fn unchecked_deref(it: T) -> *mut pair<U, V>;
}

pub trait UncheckedEquals<T>: Sized {
    unsafe fn unchecked_equals(a: T, b: T) -> bool;
}

pub trait End_2<T>: Sized {
    unsafe fn end(this: *const Self) -> raw_hash_set_const_iterator<T>;
}

pub trait FindInstruction<T, U, V, W, X>: Sized {
    unsafe fn find(this: *const Self, key: *const T) -> raw_hash_set_const_iterator<U>;
}

pub trait UncheckedDerefConstIterator<T, U, V>: Sized {
    unsafe fn unchecked_deref(it: raw_hash_set_const_iterator<T>) -> *const pair<U, V>;
}

pub trait UncheckedEqualsConstIterator<T>: Sized {
    unsafe fn unchecked_equals(a: raw_hash_set_const_iterator<T>, b: raw_hash_set_const_iterator<T>) -> bool;
}

pub trait TryEmplace<T, U, K>: Sized {
    unsafe fn try_emplace(this: *mut Self, k: *mut T) -> pair<U, bool>;
}

pub trait FindOrPrepareInsert<T, U, V, W>: Sized {
    unsafe fn find_or_prepare_insert(this: *mut Self, key: *const T) -> pair<*mut U, bool>;
}

pub trait EmplaceAt<T, U, V, W>: Sized {
    unsafe fn emplace_at(
        this: *mut Self,
        slot: *mut map_slot_type<T, U>,
        args: *const piecewise_construct_t,
        args_2: *mut V,
        args_3: *mut W,
    );
}

pub trait NonIterableIteratorAtSlot<T, U>: Sized {
    unsafe fn non_iterable_iterator_at_slot(this: *mut Self, slot: *mut T) -> U;
}

#[cfg(feature = "libv8.so")]
#[path = "../../../../../embed/third_party/abseil_cpp/absl/container/internal/raw_hash_map.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
